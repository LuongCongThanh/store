use regex::RegexSet;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

pub(crate) const PHASES: &[&str] = &[
    "spec",
    "plan",
    "g1",
    "code",
    "test-real",
    "verify",
    "review",
    "g2",
    "ship",
    "publish",
    "done",
    "respec",
    "blocked",
];
/// Old tickets predate deliveryTarget. Restore narrower saved instructions before writes.
pub(crate) fn delivery_target(s: &Value) -> Result<&str, String> {
    match s.get("deliveryTarget") {
        None => Ok("pr"),
        Some(v) => match word(v) {
            target @ ("review" | "commit" | "push" | "pr") => Ok(target),
            _ => Err("deliveryTarget must be review | commit | push | pr".into()),
        },
    }
}

const RESUME: &[&str] = &["spec", "plan", "code", "test-real", "verify", "review"];

// Keep the JS check-state diagnostic order, including simultaneous failures.
pub(crate) const SECRET_PATTERNS: [&str; 4] = [
    r"eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
    r#"(?i)"(?:[a-z]*_)?(?:password|passwd|secret|api[_-]?key|access[_-]?token|refresh[_-]?token|token)"\s*:\s*"[^"]{8,}""#,
    r"(?-u:\b)(?:(?:gh[pousr]|github_pat)_[A-Za-z0-9_]{16,}|glpat-[A-Za-z0-9_-]{16,}|xox[abeoprs]-[0-9]+-[A-Za-z0-9-]{8,})",
    r"-----BEGIN [A-Z ]*PRIVATE KEY-----",
];
pub(crate) static SECRETS: LazyLock<RegexSet> =
    LazyLock::new(|| RegexSet::new(SECRET_PATTERNS).expect("valid state patterns"));

// A malformed collection must never silently become an empty, passing check.
pub fn validate_shape(state: &Value) -> Result<(), String> {
    for name in ["slices", "blocked", "commits"] {
        if state[name].is_null() {
            continue;
        }
        let entries = state[name]
            .as_array()
            .ok_or_else(|| format!("{name} must be an array"))?;
        for (i, item) in entries.iter().enumerate() {
            if name == "slices" && !item["dependsOn"].is_null() && !item["dependsOn"].is_array() {
                return Err(format!("slices[{i}].dependsOn must be an array"));
            }
        }
    }
    Ok(())
}

pub(crate) fn items(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub(crate) fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("undefined")
}
/// Empty when missing, where `text` shows "undefined" in a message.
pub(crate) fn word(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
pub(crate) fn printable(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), String::from)
}
pub(crate) fn present(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
pub(crate) fn date_prefix(value: &str) -> bool {
    value.len() >= 10
        && value.bytes().take(10).enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

/// `retroFile`, when set, names a Markdown file under the ticket retros folder.
pub fn retro_file(state: &Value, cfg: &Value) -> Option<String> {
    let file = state.get("retroFile").filter(|f| !f.is_null())?;
    let Some(retros) = crate::config::ticket_retros(cfg) else {
        return Some("retroFile needs paths.retro".into());
    };
    let inside = file
        .as_str()
        .map(crate::config::normalize)
        .is_some_and(|f| {
            f.starts_with(&retros) && f.ends_with(".md") && !f.split('/').any(|part| part == "..")
        });
    (!inside).then(|| format!("retroFile must be a .md file under {retros}"))
}
pub fn problems(state: &Value, expected: &str, real_api: bool) -> Vec<String> {
    let mut out = Vec::new();
    let phase = text(&state["phase"]);
    let blocked = items(&state["blocked"]);
    if !present(&state["key"]) {
        out.push("key is missing".into());
    }
    if !PHASES.contains(&phase) {
        out.push(format!("phase must be one of {}", PHASES.join(" | ")));
    }
    if phase == "test-real" && !real_api {
        out.push("phase test-real needs the real-api capability".into());
    }
    if present(&state["type"]) && !matches!(text(&state["type"]), "story" | "bug") {
        out.push("type must be story | bug".into());
    }
    if let Err(error) = delivery_target(state) {
        out.push(error);
    }
    let blocked_at_spec = phase == "blocked" && blocked.iter().all(|b| b["resumePhase"] == "spec");
    if phase != "spec" && !blocked_at_spec {
        for field in ["branch", "next", "mode"] {
            if !present(&state[field]) {
                out.push(format!("{field} is required from plan onward"));
            }
        }
    }
    for (field, choices) in [
        ("mode", ["lite", "full"]),
        ("pushMode", ["one-commit", "each"]),
    ] {
        if present(&state[field]) && !choices.contains(&text(&state[field])) {
            out.push(format!("{field} must be {}", choices.join(" | ")));
        }
    }
    for gate in ["g1", "g2"] {
        let value = &state["gates"][gate];
        if present(value) && !date_prefix(text(value)) {
            out.push(format!("gates.{gate} must be a date"));
        }
    }
    check_slices(state, &mut out);
    for (i, b) in blocked.iter().enumerate() {
        let label = b["ac"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| format!("blocked[{i}]"));
        for field in [
            "ac",
            "summary",
            "since",
            "request",
            "recheck",
            "decision",
            "resumePhase",
        ] {
            if !present(&b[field]) {
                out.push(format!("{label}: blocker needs {field}"));
            }
        }
        if present(&b["decision"])
            && !matches!(text(&b["decision"]), "wait" | "continue" | "wip-commit")
        {
            out.push(format!(
                "{label}: decision must be wait | continue | wip-commit"
            ));
        }
        let resume = text(&b["resumePhase"]);
        if present(&b["resumePhase"]) && !RESUME.contains(&resume) {
            out.push(format!("{label}: resumePhase {resume} is not resumable"));
        }
    }
    if phase == "blocked" && blocked.is_empty() {
        out.push("phase blocked needs at least one blocker".into());
    }
    for (i, c) in items(&state["commits"]).iter().enumerate() {
        let sha = text(&c["sha"]);
        if !(7..=40).contains(&sha.len())
            || !sha.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
        {
            out.push(format!("commits[{i}].sha must be a git sha"));
        }
    }
    if SECRETS.is_match(&state.to_string()) {
        out.push("state holds a token-shaped value; remove it (the state is committed)".into());
    }
    if !expected.is_empty() && phase != expected {
        out.push(format!("phase is {phase}, expected {expected}"));
    }
    out
}

fn check_slices(state: &Value, out: &mut Vec<String>) {
    let slices = items(&state["slices"]);
    if slices.is_empty() {
        return;
    }
    let mut incoming = HashMap::new();
    let mut duplicates = HashSet::new();
    for slice in slices {
        let id = text(&slice["id"]);
        if incoming.insert(id, 0usize).is_some() && duplicates.insert(id) {
            out.push(format!("duplicate slice id {id}"));
        }
    }
    let mut dependents: HashMap<&str, HashSet<&str>> = HashMap::new();
    for slice in slices {
        let id = text(&slice["id"]);
        if !matches!(text(&slice["status"]), "todo" | "code" | "done") {
            out.push(format!("{id}: status must be todo | code | done"));
        }
        for dep in items(&slice["dependsOn"]).iter().map(text) {
            if incoming.contains_key(dep) {
                *incoming.get_mut(id).unwrap() += 1;
                dependents.entry(dep).or_default().insert(id);
            } else {
                out.push(format!("{id}: dependsOn unknown slice {dep}"));
            }
        }
    }
    if duplicates.is_empty() {
        let mut ready: Vec<_> = incoming
            .iter()
            .filter_map(|(&id, &n)| (n == 0).then_some(id))
            .collect();
        let mut visited = 0;
        while let Some(id) = ready.pop() {
            visited += 1;
            for child in dependents.get(id).into_iter().flatten() {
                let count = incoming.get_mut(child).unwrap();
                *count -= 1;
                if *count == 0 {
                    ready.push(child);
                }
            }
        }
        if visited < slices.len() {
            out.push("slices.dependsOn has a cycle".into());
        }
    }
    if state["phase"] != "code" {
        return;
    }
    let Some(current) = slices
        .iter()
        .find(|s| s.get("id") == state.get("currentSlice"))
    else {
        let id = state
            .get("currentSlice")
            .map(Value::to_string)
            .unwrap_or_else(|| "undefined".into());
        out.push(format!("currentSlice {id} is not a slice"));
        return;
    };
    let done: HashSet<_> = slices
        .iter()
        .filter(|s| s["status"] == "done")
        .map(|s| text(&s["id"]))
        .collect();
    let waiting: Vec<_> = items(&current["dependsOn"])
        .iter()
        .map(text)
        .filter(|id| !done.contains(id))
        .collect();
    if !waiting.is_empty() && current["status"] != "done" {
        out.push(format!(
            "currentSlice {} waits for {}",
            text(&current["id"]),
            waiting.join(", ")
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn valid_minimal_spec() {
        assert!(problems(&json!({"key":"P-1","phase":"spec"}), "", false).is_empty());
    }

    #[test]
    fn cycle_detection_ignores_external_edges() {
        let mut out = vec![];
        check_slices(
            &json!({"slices":[{"id":"A","status":"todo","dependsOn":["B","X"]},{"id":"B","status":"todo","dependsOn":["A"]}]}),
            &mut out,
        );
        assert_eq!(
            out,
            [
                "A: dependsOn unknown slice X",
                "slices.dependsOn has a cycle"
            ]
        );
    }
}
