use crate::{read_json, state::items, Value};
use std::{path::Path, sync::LazyLock};

static DEFAULTS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../config/defaults.json")).expect("valid defaults")
});

// Read a setting by JSON pointer. A missing or wrongly typed value yields the shared default.
fn setting<'a, T>(cfg: &'a Value, at: &str, read: impl Fn(&'a Value) -> Option<T>) -> T {
    cfg.pointer(at)
        .and_then(&read)
        .or_else(|| DEFAULTS.pointer(at).and_then(&read))
        .unwrap_or_else(|| panic!("no default for {at}"))
}
pub fn string<'a>(cfg: &'a Value, at: &str) -> &'a str {
    setting(cfg, at, Value::as_str)
}
pub fn integer(cfg: &Value, at: &str) -> u64 {
    setting(cfg, at, Value::as_u64)
}
pub fn number(cfg: &Value, at: &str) -> f64 {
    setting(cfg, at, Value::as_f64)
}
pub fn strings<'a>(cfg: &'a Value, at: &str) -> Vec<&'a str> {
    setting(cfg, at, Value::as_array)
        .iter()
        .filter_map(Value::as_str)
        .collect()
}
/// A path as git prints it: forward slashes, no leading `./`.
pub fn normalize(path: &str) -> String {
    let path = path.replace('\\', "/");
    let mut rest = path.as_str();
    while let Some(next) = rest.strip_prefix("./") {
        rest = next
    }
    rest.to_owned()
}
fn folder_prefix(path: &str) -> Option<String> {
    let path = normalize(path);
    let path = path.trim_end_matches('/');
    (!path.is_empty() && path != ".").then(|| format!("{path}/"))
}
/// A configured folder as a `/`-terminated prefix of git paths; `None` when unset or the root.
pub fn folder(cfg: &Value, at: &str) -> Option<String> {
    folder_prefix(string(cfg, at))
}
/// Where ticket retros live: `tickets/` in the retro folder.
pub fn ticket_retros(cfg: &Value) -> Option<String> {
    folder(cfg, "/paths/retro").map(|retro| format!("{retro}tickets/"))
}
pub fn starts_with_any(cfg: &Value, at: &str, file: &str) -> bool {
    strings(cfg, at).iter().any(|p| file.starts_with(p))
}
/// `commands.<name>`, when set.
pub fn command<'a>(cfg: &'a Value, name: &str) -> Option<&'a str> {
    cfg["commands"][name].as_str().filter(|c| !c.is_empty())
}
/// Patterns in the config are JavaScript regular expressions.
pub fn pattern(source: &str) -> Result<regress::Regex, String> {
    regress::Regex::new(source).map_err(|e| format!("bad regex {source}: {e}"))
}
/// Text as a literal part of such a pattern.
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            out.push('\\')
        }
        out.push(c)
    }
    out
}

pub fn version(data: &Value, name: &str) -> Result<(), String> {
    if let Some(v) = data.get("schemaVersion") {
        if v != 1 {
            return Err(format!("Unsupported schemaVersion in {name}: {v}"));
        }
    }
    Ok(())
}
pub fn load() -> Result<Option<Value>, String> {
    let cfg = read_json(Path::new("delivery.config.json"))?;
    if let Some(c) = &cfg {
        version(c, "delivery.config.json")?;
        if !c["paths"]["state"].is_null() && !c["paths"]["state"].is_string() {
            return Err("paths.state must be a string".into());
        }
    }
    Ok(cfg)
}
pub fn problems(value: &Value) -> Result<Vec<String>, String> {
    let schema: Value =
        serde_json::from_str(include_str!("../../config/delivery.config.schema.json"))
            .map_err(|e| format!("config schema: {e}"))?;
    let mut out = Vec::new();
    validate(value, &schema, &schema, "", &mut out);
    retired_scripts(value, &mut out);
    Ok(out)
}
/// Configs written for earlier versions call the skill's Node.js scripts, which no longer exist.
fn retired_scripts(cfg: &Value, out: &mut Vec<String>) {
    let script = regex::Regex::new(r#"\{skill\}/[^\s"]*?([\w-]+)\.mjs"#).unwrap();
    let mut check = |at: String, command: &Value| {
        if let Some(found) = command.as_str().and_then(|c| script.captures(c)) {
            out.push(format!("{at}: the skill has no Node.js scripts any more: replace `node {}` with `{{dt}} {}`", &found[0], &found[1]))
        }
    };
    for (name, command) in cfg["commands"].as_object().into_iter().flatten() {
        check(format!("commands.{name}"), command)
    }
    for (name, capability) in cfg["capabilities"].as_object().into_iter().flatten() {
        for field in ["check", "tool", "command"] {
            check(format!("capabilities.{name}.{field}"), &capability[field])
        }
    }
    for (i, script) in items(&cfg["projectScripts"]).iter().enumerate() {
        check(format!("projectScripts[{i}].command"), &script["command"])
    }
}
fn validate(v: &Value, rule: &Value, schema: &Value, at: &str, out: &mut Vec<String>) {
    let rule = rule["$ref"]
        .as_str()
        .and_then(|s| schema.pointer(s.trim_start_matches('#')))
        .unwrap_or(rule);
    let name = if at.is_empty() { "(root)" } else { at };
    let actual = match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::String(_) => "string",
        Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        _ => "number",
    };
    let types: Vec<_> = rule["type"]
        .as_str()
        .into_iter()
        .chain(items(&rule["type"]).iter().filter_map(Value::as_str))
        .collect();
    if !(types.is_empty()
        || types.contains(&actual)
        || actual == "integer" && types.contains(&"number"))
    {
        out.push(format!(
            "{name}: expected {}, got {actual}",
            types.join(" or ")
        ));
        return;
    }
    if let Some(choices) = rule["enum"].as_array() {
        if !choices.contains(v) {
            let names = choices
                .iter()
                .map(|val| {
                    val.as_str()
                        .map(String::from)
                        .unwrap_or_else(|| val.to_string())
                })
                .collect::<Vec<_>>();
            out.push(format!("{name}: must be one of {}", names.join(", ")));
        }
    }
    if let (Some(n), Some(min)) = (v.as_f64(), rule["minimum"].as_f64()) {
        if n < min {
            out.push(format!("{name}: must be ≥ {min}"))
        }
    }
    if rule["format"] == "regex" {
        if let Some(pattern) = v.as_str() {
            if let Err(e) = regress::Regex::new(pattern) {
                out.push(format!("{name}: invalid regex ({e})"))
            }
        }
    }
    if let Some(r) = rule.get("items") {
        for (i, child) in items(v).iter().enumerate() {
            validate(child, r, schema, &format!("{at}[{i}]"), out)
        }
    }
    if let Some(obj) = v.as_object() {
        for k in items(&rule["required"]).iter().filter_map(Value::as_str) {
            if !obj.contains_key(k) {
                out.push(format!("{name}: missing {k}"))
            }
        }
        for (k, child) in obj {
            let field = if at.is_empty() {
                k.clone()
            } else {
                format!("{at}.{k}")
            };
            let r = rule["properties"]
                .get(k)
                .unwrap_or(&rule["additionalProperties"]);
            if r == false {
                out.push(format!("{field}: unknown field"))
            } else if r.is_object() {
                validate(child, r, schema, &field, out)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_prefixes_read_like_git_paths() {
        for (configured, prefix) in [
            ("docs/tickets", Some("docs/tickets/")),
            ("docs/tickets/", Some("docs/tickets/")),
            ("./docs\\tickets\\", Some("docs/tickets/")),
            ("././docs", Some("docs/")),
            ("", None),
            (".", None),
            ("./", None),
            ("/", None),
        ] {
            assert_eq!(
                folder_prefix(configured).as_deref(),
                prefix,
                "{configured:?}"
            );
        }
        assert_eq!(
            normalize(".\\.delivery\\retro-queue.md"),
            ".delivery/retro-queue.md"
        );
    }
}
