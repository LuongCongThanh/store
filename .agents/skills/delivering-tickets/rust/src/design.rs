use crate::{
    docs::{deliverable, expand, filled, Documents},
    read_json,
    scope::directories,
    state::{items, present, text},
    Output, Value,
};
use regex::Regex;
use std::{collections::HashSet, path::Path};
const RULES: [(&str, &str, &str); 12] = [
    ("business-rule", "unit", ""),
    ("numeric-boundary", "unit", "boundary-value"),
    ("validation", "unit", "equivalence-partition"),
    ("multi-condition", "unit", "decision-table"),
    ("workflow", "mocked-e2e", "state-transition"),
    ("endpoint-change", "service-contract", ""),
    ("ui-change", "component", ""),
    ("user-flow", "mocked-e2e", ""),
    ("backend-dependent", "real-api", ""),
    ("layout-change", "visual", ""),
    ("screen-or-modal", "a11y", ""),
    ("form-or-modal", "keyboard", ""),
];
const LAYERS: [(&str, &[&str]); 4] = [
    ("unit", &["unit", "service-contract", "component", "hook"]),
    ("e2e", &["mocked-e2e", "a11y", "keyboard"]),
    ("visual", &["visual"]),
    ("real", &["real-api"]),
];
fn capability(layer: &str) -> Option<&str> {
    match layer {
        "mocked-e2e" | "keyboard" => Some("e2e"),
        "visual" | "a11y" | "real-api" => Some(layer),
        _ => None,
    }
}
fn nonempty(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
}
fn strings(v: &Value) -> bool {
    !items(v).is_empty() && items(v).iter().all(nonempty)
}
fn list<'a>(ac: &'a Value, field: &str, id: &str, p: &mut Vec<String>) -> Vec<&'a str> {
    let v = &ac[field];
    if field == "techniques" && v.is_null() {
        return vec![];
    }
    if !v.is_array() || !items(v).iter().all(nonempty) {
        p.push(format!(
            "{id}: {field} must be an array of non-empty strings"
        ));
        return vec![];
    }
    let mut seen = HashSet::new();
    let values: Vec<_> = items(v)
        .iter()
        .map(text)
        .filter(|k| seen.insert(*k))
        .collect();
    if items(v).len() != values.len() {
        p.push(format!("{id}: {field} must not contain duplicates"))
    }
    values
}
fn checks(ac: &Value, tech: &[&str], out: &mut Vec<String>) {
    let id = text(&ac["id"]);
    let c = &ac["techniqueChecks"];
    if !tech.is_empty() && !c.is_object() {
        out.push(format!(
            "{id}: techniqueChecks object is required for declared techniques"
        ));
        return;
    }
    let points = items(&c["boundary-value"]);
    if tech.contains(&"boundary-value")
        && (points.is_empty()
            || points
                .iter()
                .any(|r| !present(&r["variable"]) || !strings(&r["points"])))
    {
        out.push(format!(
            "{id}: boundary-value requires [{{ variable, points: [...] }}]"
        ))
    }
    let partitions = &c["equivalence-partition"];
    if tech.contains(&"equivalence-partition")
        && (!strings(&partitions["valid"]) || !strings(&partitions["invalid"]))
    {
        out.push(format!(
            "{id}: equivalence-partition requires non-empty valid and invalid arrays"
        ))
    }
    if tech.contains(&"decision-table") {
        let conditions = &c["decision-table"]["conditions"];
        let rules = items(&c["decision-table"]["rules"]);
        if !strings(conditions)
            || items(conditions).len() < 2
            || rules.len() < 2
            || rules.iter().any(|r| {
                !nonempty(&r["outcome"])
                    || items(conditions)
                        .iter()
                        .any(|k| r["when"].get(text(k)).is_none())
            })
        {
            out.push(format!("{id}: decision-table requires >=2 conditions and >=2 complete {{ when, outcome }} rules"))
        }
    }
    if tech.contains(&"state-transition") {
        let ok = |name: &str| {
            let rows = items(&c["state-transition"][name]);
            !rows.is_empty()
                && rows.iter().all(|r| {
                    ["from", "event", "outcome"].iter().all(|k| present(&r[*k]))
                        && (name == "invalid" || present(&r["to"]))
                })
        };
        if !ok("valid") || !ok("invalid") {
            out.push(format!("{id}: state-transition requires valid {{ from, event, to, outcome }} and invalid {{ from, event, outcome }} rows"))
        }
    }
}
fn validate(acs: &[Value], cfg: &Value, out: &mut Vec<String>) {
    let valid_id = Regex::new("^AC[0-9]+$").unwrap();
    let off =
        |l: &str| capability(l).is_some_and(|cap| cfg["capabilities"][cap]["enabled"] != true);
    let mut seen = HashSet::new();
    if acs.iter().any(|a| !seen.insert(text(&a["id"]))) {
        out.push("AC ids must be unique".into())
    }
    for (i, a) in acs.iter().enumerate() {
        let fallback = format!("acs[{i}]");
        let id = a["id"].as_str().unwrap_or(&fallback);
        if !valid_id.is_match(id) {
            out.push(format!("acs[{i}].id must match AC<digits>"))
        }
        let traits = list(a, "traits", id, out);
        let layers = list(a, "layers", id, out);
        let tech = list(a, "techniques", id, out);
        if traits.is_empty() {
            out.push(format!("{id}: traits must not be empty"))
        }
        for t in traits {
            let Some((_, l, k)) = RULES.iter().find(|(name, _, _)| *name == t) else {
                out.push(format!("{id}: unknown trait {t}"));
                continue;
            };
            if !off(l) && !layers.contains(l) {
                out.push(format!("{id}: {t} requires layer {l}"))
            }
            if !k.is_empty() && !tech.contains(k) {
                out.push(format!("{id}: {t} requires technique {k}"))
            }
        }
        for l in &layers {
            if !LAYERS.iter().any(|(_, ls)| ls.contains(l)) {
                out.push(format!("{id}: unknown layer {l}"))
            } else if off(l) {
                out.push(format!(
                    "{id}: layer {l} needs capability {}, which is off",
                    capability(l).unwrap()
                ))
            }
        }
        for k in &tech {
            if !RULES.iter().any(|(_, _, t)| k == t) {
                out.push(format!("{id}: unknown technique {k}"))
            }
        }
        checks(a, &tech, out);
        if layers.is_empty() {
            out.push(format!("{id}: layers must not be empty"))
        }
        if !strings(&a["cases"]) {
            out.push(format!(
                "{id}: cases must name at least one observable outcome"
            ))
        }
    }
}
pub fn run(cfg: &Value, key: &str) -> Output {
    let file = format!("{}test-design.json", directories(cfg, key)[1]);
    let v = read_json(Path::new(&file))?.ok_or_else(|| {
        format!("Missing {file}: write it in phase 2 (reference/test-design.md).")
    })?;
    let acs = v
        .as_array()
        .or_else(|| v["acs"].as_array())
        .ok_or_else(|| format!("{file} must be an array or {{ \"acs\": [...] }}"))?;
    let docs = Documents::load(cfg, key)?;
    let owners = docs.owners();
    if owners.is_empty() {
        return Err(format!(
            "No AC rows read from {}{key}-spec.md section \"## 2.\"",
            docs.dir
        ));
    }
    let active: Vec<_> = owners
        .iter()
        .filter(|(_, owner)| deliverable(owner))
        .map(|(id, _)| id.as_str())
        .collect();
    let mut out = vec![];
    validate(acs, cfg, &mut out);
    let rows = docs.tests();
    let mut map = std::collections::HashMap::new();
    for row in &rows {
        for id in expand(row.get("ac"), true)? {
            if map.insert(id.clone(), row).is_some() {
                out.push(format!("{id}: duplicate rows in the test table"))
            }
        }
    }
    let entry = |id: &str| acs.iter().rev().find(|a| a["id"] == id);
    for id in &active {
        if entry(id).is_none() {
            out.push(format!("{id}: missing from test-design.json"))
        }
    }
    let mut seen = HashSet::new();
    for id in acs.iter().map(|a| text(&a["id"])) {
        if seen.insert(id) && !active.contains(&id) {
            out.push(format!(
                "{id}: test-design entry is not a deliverable spec AC"
            ))
        }
    }
    for id in &active {
        if !map.contains_key(*id) {
            out.push(format!("{id}: missing from the test table"))
        }
    }
    for id in active {
        if let (Some(ac), Some(row)) = (entry(id), map.get(id)) {
            for (name, allowed) in LAYERS {
                let declared = items(&ac["layers"])
                    .iter()
                    .any(|v| allowed.contains(&text(v)));
                let planned = filled(row.get(name));
                if declared && !planned {
                    out.push(format!(
                        "{id}: manifest layer for {name} has no test in the plan"
                    ))
                }
                if !declared && planned {
                    out.push(format!(
                        "{id}: plan {name} test has no matching manifest layer"
                    ))
                }
            }
        }
    }
    if out.is_empty() {
        Ok((0, format!("TEST DESIGN OK ({} AC)", acs.len())))
    } else {
        Ok(crate::red("test design", out, "TEST DESIGN RED"))
    }
}
