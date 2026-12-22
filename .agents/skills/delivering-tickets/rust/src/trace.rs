use crate::{
    config,
    docs::*,
    scope::{changed, directories, git, test_pattern},
    ship::committed,
    state::items,
    Output, Value,
};
use regex::Regex;
use std::{fs, path::Path};

fn evidence(
    owners: &[(String, String)],
    s: &Value,
    index: &str,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let mut pass = vec![];
    let mut real = vec![];
    for row in table(index) {
        if row.get("result").to_ascii_lowercase().starts_with("pass") {
            let ids = expand(row.get("ac"), true)?;
            if row.get("kind").to_ascii_lowercase().contains("real") {
                real.extend(ids.clone())
            }
            for id in ids {
                if !pass.contains(&id) {
                    pass.push(id)
                }
            }
        }
    }
    let blocked: Vec<_> = items(&s["blocked"])
        .iter()
        .filter(|b| b["decision"] == "continue" || b["decision"] == "wip-commit")
        .filter_map(|b| b["ac"].as_str())
        .collect();
    let active: Vec<_> = owners
        .iter()
        .filter(|(_, o)| deliverable(o))
        .map(|(k, _)| k.as_str())
        .collect();
    for id in &active {
        if !pass.iter().any(|v| v == id) && !blocked.contains(id) {
            out.push(format!("{id}: no PASS evidence and no accepted blocker"))
        }
    }
    for id in blocked {
        if real.iter().any(|v| v == id) {
            out.push(format!("{id}: real-API PASS exists, resolve its blocker"))
        }
    }
    for id in pass {
        if !active.contains(&id.as_str()) {
            out.push(format!(
                "{id}: evidence for an AC the spec does not deliver"
            ))
        }
    }
    Ok(())
}
pub fn run(cfg: &Value, s: &Value, key: &str, since: &str, no_real: bool) -> Output {
    let docs = Documents::load(cfg, key)?;
    let mut errors = vec![];
    let mut sizes = vec![];
    for (kind, doc) in [
        ("spec", Some(&docs.spec)),
        ("plan", docs.plan.as_ref()),
        ("report", docs.report.as_ref()),
    ] {
        if let Some(doc) = doc {
            let size = doc.chars().count();
            let limit = config::integer(cfg, &format!("/docLimits/{kind}"));
            sizes.push(format!("{kind} {size} chars"));
            if limit != 0 && size as u64 > limit {
                errors.push(format!(
                    "{}{key}-{kind}.md is {size} chars, over the {kind} cap of {limit} chars",
                    docs.dir
                ))
            }
        }
    }
    let owners = docs.owners();
    if owners.is_empty() {
        return Err(format!(
            "No AC rows read from {}{key}-spec.md section \"## 2.\"",
            docs.dir
        ));
    }
    let known = git(&[
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ])?;
    let mut files = changed(if since.is_empty() {
        s["sinceRef"].as_str().unwrap_or("")
    } else {
        since
    })?;
    files.extend(committed(cfg, s, key));
    files.sort();
    files.dedup();
    let mut e2e = String::new();
    for f in files {
        if config::starts_with_any(cfg, "/e2ePaths", &f) && Path::new(&f).is_file() {
            e2e.push_str(&fs::read_to_string(f).map_err(|e| e.to_string())?);
            e2e.push('\n');
        }
    }
    let rows = docs.tests();
    let cases = by_ac(&rows)?;
    let enabled = |name: &str| cfg["capabilities"][name]["enabled"] == true;
    let existing = Regex::new(r"(?i)\blocal\s*\(existing\)").unwrap();
    let test_file = test_pattern(cfg)?;
    for (id, who) in &owners {
        if !deliverable(who) {
            continue;
        }
        let Some((_, r)) = cases.iter().find(|(i, _)| i == id) else {
            errors.push(format!("{id}: no row in the test table"));
            continue;
        };
        if owner(who, "local") {
            if !filled(r.get("unit")) {
                errors.push(format!("{id}: needs a unit / component test"))
            }
            if enabled("e2e") && !existing.is_match(who) && !filled(r.get("e2e")) {
                errors.push(format!("{id}: needs an E2E test"))
            }
        }
        if !no_real
            && enabled("real-api")
            && (owner(who, "display") || owner(who, "external"))
            && !filled(r.get("real"))
        {
            errors.push(format!("{id}: needs a real-API test"));
        }
        for cell in r.get("unit").split(char::from(96)).skip(1).step_by(2) {
            let f = cell.split(':').next().unwrap_or("").trim();
            if test_file.find(f).is_some()
                && !Path::new(f).exists()
                && !known
                    .split_terminator('\0')
                    .any(|p| p.ends_with(&format!("/{f}")))
            {
                errors.push(format!("{id}: test file {f} does not exist"))
            }
        }
        let columns = [
            r.get("e2e"),
            r.get("visual"),
            if no_real { "" } else { r.get("real") },
        ]
        .join(" ");
        for tc in expand(&columns, false)? {
            if !crate::docs::has_id(&e2e, &tc) {
                errors.push(format!("{id}: {tc} not found in the ticket's E2E files"));
            }
        }
    }
    for (id, _) in cases {
        if !owners.iter().any(|(k, _)| k == &id) {
            errors.push(format!("{id}: test row for an AC the spec does not have"))
        }
    }
    if matches!(
        s["phase"].as_str(),
        Some("review" | "g2" | "ship" | "publish" | "done")
    ) {
        if let Some(index) = read(&format!("{}INDEX.md", directories(cfg, key)[2]))? {
            evidence(&owners, s, &index, &mut errors)?
        }
    }
    let failed = !errors.is_empty();
    let mut lines = errors
        .iter()
        .map(|p| format!("FAIL trace: {p}"))
        .collect::<Vec<_>>();
    lines.push(format!(
        "AC TRACE {} ({})",
        if failed { "RED" } else { "OK" },
        sizes.join(" · ")
    ));
    Ok((failed.into(), lines.join("\n")))
}
