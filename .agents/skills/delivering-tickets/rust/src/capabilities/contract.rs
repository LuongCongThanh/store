//! The part of an OpenAPI / Swagger document a ticket depends on, and how it differs from the version saved for it.
use crate::{
    config::pattern,
    http,
    project::{self, Ticket},
    read_json,
    state::word,
    workflow, Args, Output, Value,
};
use serde_json::{json, Map};
use sha2::{Digest, Sha256};
use std::{cmp::Ordering, collections::HashMap, fs, path::Path};

// The saved hashes were made by JavaScript, so key order and number spelling follow JSON.stringify.
fn utf16(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
fn array_index(key: &str) -> Option<u32> {
    let n: u32 = key.parse().ok()?;
    (n != u32::MAX && n.to_string() == key).then_some(n)
}
fn key_order(a: &str, b: &str) -> Ordering {
    match (array_index(a), array_index(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        _ => utf16(a, b),
    }
}
fn number(n: &serde_json::Number) -> Value {
    let Some(f) = n.as_f64().filter(|f| f.is_finite()) else {
        return Value::Number(n.clone());
    };
    let text = if f == 0. {
        "0".into()
    } else if (1e-6..1e21).contains(&f.abs()) {
        f.to_string()
    } else {
        let text = format!("{f:e}");
        if f.abs() >= 1. {
            text.replace('e', "e+")
        } else {
            text
        }
    };
    serde_json::from_str(&text).unwrap_or_else(|_| Value::Number(n.clone()))
}
/// Sorted keys, plain numbers, no examples.
fn canonical(node: &Value) -> Value {
    match node {
        Value::Array(list) => list.iter().map(canonical).collect(),
        Value::Object(map) => {
            // why: examples are edited for other reasons; a changed example is not a contract change.
            let mut keys: Vec<_> = map
                .keys()
                .filter(|k| !matches!(k.as_str(), "example" | "examples"))
                .collect();
            keys.sort_by(|a, b| key_order(a, b));
            let entry = |k: &String| (k.clone(), canonical(&map[k]));
            Value::Object(keys.into_iter().map(entry).collect())
        }
        Value::Number(n) => number(n),
        other => other.clone(),
    }
}

/// OpenAPI 3 refs (#/components/schemas/X) and Swagger 2 refs (#/definitions/X).
fn visit(node: &Value, all: &Value, schemas: &mut Map<String, Value>) {
    let name = node["$ref"].as_str().and_then(|r| {
        r.strip_prefix("#/components/schemas/")
            .or_else(|| r.strip_prefix("#/definitions/"))
    });
    if let Some(name) = name.filter(|n| !n.is_empty() && !schemas.contains_key(*n)) {
        schemas.insert(name.into(), all[name].clone());
        visit(&all[name], all, schemas);
    }
    match node {
        Value::Array(list) => list.iter().for_each(|v| visit(v, all, schemas)),
        Value::Object(map) => map.values().for_each(|v| visit(v, all, schemas)),
        _ => {}
    }
}

struct Scoped {
    contract: Value,
    sha: String,
    paths: usize,
    schemas: usize,
}
/// The paths matching `scope` plus every schema they reference, transitively.
fn scoped(doc: &Value, scope: &str) -> Result<Scoped, String> {
    let matching = pattern(scope)?;
    let paths: Map<String, Value> = doc["paths"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(route, _)| matching.find(route).is_some())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let all = match &doc["components"]["schemas"] {
        Value::Null => &doc["definitions"],
        schemas => schemas,
    };
    let mut schemas = Map::new();
    paths.values().for_each(|v| visit(v, all, &mut schemas));
    let (path_count, schema_count) = (paths.len(), schemas.len());
    let contract = canonical(&json!({"paths": paths, "schemas": schemas}));
    let sha = format!("{:x}", Sha256::digest(contract.to_string()));
    Ok(Scoped {
        contract,
        sha: sha[..12].into(),
        paths: path_count,
        schemas: schema_count,
    })
}

fn flatten(node: &Value, prefix: String, out: &mut HashMap<String, String>) {
    let below = |key: &str| {
        if prefix.is_empty() {
            key.to_string()
        } else {
            format!("{prefix}.{key}")
        }
    };
    match node {
        Value::Array(list) if !list.is_empty() => {
            for (i, v) in list.iter().enumerate() {
                flatten(v, below(&i.to_string()), out)
            }
        }
        Value::Object(map) if !map.is_empty() => {
            for (k, v) in map {
                flatten(v, below(k), out)
            }
        }
        leaf => {
            out.insert(prefix, leaf.to_string());
        }
    }
}
/// Leaf by leaf: `<dotted path>: <old> -> <new>`; empty when the contracts are the same.
fn difference(before: &Value, after: &Value) -> Vec<String> {
    let (mut a, mut b) = (HashMap::new(), HashMap::new());
    flatten(before, String::new(), &mut a);
    flatten(after, String::new(), &mut b);
    let added = b.keys().filter(|k| !a.contains_key(*k));
    let mut keys: Vec<_> = a
        .keys()
        .chain(added)
        .filter(|k| a.get(*k) != b.get(*k))
        .collect();
    keys.sort_by(|a, b| utf16(a, b));
    let show = |side: &HashMap<String, String>, k: &String| {
        side.get(k).cloned().unwrap_or_else(|| "undefined".into())
    };
    keys.iter()
        .map(|k| format!("{k}: {} -> {}", show(&a, k), show(&b, k)))
        .collect()
}

fn read_source(source: &str, options: &Value) -> Result<Value, String> {
    if source.starts_with("http://") || source.starts_with("https://") {
        let mut headers = vec![("Accept".to_string(), "application/json".to_string())];
        for (name, value) in options["headers"].as_object().into_iter().flatten() {
            headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
            headers.push((name.clone(), word(value).into()));
        }
        let response = http::send(&http::Request {
            method: "GET",
            url: source,
            headers: &headers,
            body: None,
        })?;
        if !response.ok() {
            return Err(format!("HTTP {} for {source}", response.status));
        }
        return serde_json::from_str(&response.body)
            .map_err(|_| format!("Invalid JSON in {source}"));
    }
    if !Path::new(source).exists() {
        return Err(format!("no contract file {source}"));
    }
    if !source.to_lowercase().ends_with(".json") {
        return Err(format!(
            "{source}: only JSON contracts are read; convert YAML first (the project's tool)"
        ));
    }
    Ok(read_json(Path::new(source))?.unwrap_or(Value::Null))
}

pub fn run(cfg: &Value, key: &str, a: &Args) -> Output {
    let mut ticket = Ticket::load(key, cfg)?;
    if ticket.data.is_null() {
        return Err(format!("Missing state for {key}"));
    }
    check(cfg, key, a, &mut ticket).map_err(|e| format!("CONTRACT RED: {e}"))?
}
/// The outer error is a contract that cannot be read; the inner one is wrong usage.
fn check(cfg: &Value, key: &str, a: &Args, ticket: &mut Ticket) -> Result<Output, String> {
    let saved = ticket.data["sources"]["apiContract"].clone();
    let options = &cfg["capabilities"]["api-contract"];
    let first = |values: [&str; 3]| values.into_iter().find(|v| !v.is_empty()).map(String::from);
    let from = first([
        a.get("source"),
        word(&saved["source"]),
        word(&options["source"]),
    ]);
    let scope = first([a.get("pattern"), word(&saved["pattern"]), ""]);
    let (Some(from), Some(scope)) = (from, scope) else {
        return Ok(Err(
            "needs --source (or capabilities.api-contract.source) and --pattern the first time"
                .into(),
        ));
    };
    let accept = a.has("accept");
    let now = scoped(&read_source(&from, options)?, &scope)?;
    if now.paths == 0 {
        return Ok(Ok((
            1,
            format!("CONTRACT RED: no path matches {scope} in {from}"),
        )));
    }
    let head = format!(
        "scoped {} ({} paths · {} schemas)",
        now.sha, now.paths, now.schemas
    );
    let snapshot = format!(
        "{}sources/api-contract.json",
        crate::scope::directories(cfg, key)[1]
    );
    let file = Path::new(&snapshot);
    let saved_sha = word(&saved["scopedSha256"]);
    let mut lines = vec![];
    let mut code = 0;
    match read_json(file)?.filter(|_| !saved_sha.is_empty()) {
        None => lines.push(format!("CONTRACT NEW {head}")),
        Some(before) => {
            let diff = difference(&before, &now.contract);
            if diff.is_empty() {
                lines.push(format!("CONTRACT SAME {head}"))
            } else {
                lines.push(format!(
                    "CONTRACT CHANGED {saved_sha} -> {} ({} fields)",
                    now.sha,
                    diff.len()
                ));
                lines.extend(diff.iter().take(40).map(|l| format!("  {l}")));
                if diff.len() > 40 {
                    lines.push(format!("  … {} more", diff.len() - 40))
                }
                code = u8::from(!accept)
            }
        }
    }
    if accept {
        fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        project::atomic(file, &now.contract)?;
        ticket.data["sources"]["apiContract"] = json!({
            "source": from, "pattern": scope, "scopedSha256": now.sha, "version": now.sha,
            "snapshot": snapshot, "fetchedAt": workflow::now()
        });
        ticket.save()?;
        lines.push(format!(
            "ACCEPTED {}: snapshot {snapshot}; run check-source-fingerprint --key {key} --update",
            now.sha
        ));
    } else if saved_sha.is_empty() {
        code = 1;
        lines.push("not saved yet: run again with --accept once the user agrees this is the contract the ticket builds on".into())
    }
    Ok(Ok((code, lines.join("\n"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_keys_follow_json_stringify() {
        let text = r#"{"b":1.0,"10":1e3,"2":-0.0,"a":[1.50,1e21,1e-7,0.1],"é":12345678901234567890,"example":1}"#;
        let node: Value = serde_json::from_str(text).unwrap();
        assert_eq!(
            canonical(&node).to_string(),
            r#"{"2":0,"10":1000,"a":[1.5,1e+21,1e-7,0.1],"b":1,"é":12345678901234567000}"#
        );
    }

    #[test]
    fn schemas_are_followed_through_cycles_and_missing_ones_are_null() {
        let doc = json!({"paths":{"/a":{"x":[{"$ref":"#/definitions/A"}]},"/b":{"$ref":"#/definitions/C"}},
            "definitions":{"A":{"next":{"$ref":"#/definitions/A"},"gone":{"$ref":"#/definitions/B"}},"C":{}}});
        let s = scoped(&doc, "^/a").unwrap();
        assert_eq!((s.paths, s.schemas), (1, 2));
        assert_eq!(s.contract["schemas"]["B"], Value::Null);
        assert!(scoped(&doc, "(").is_err());
    }

    #[test]
    fn differences_are_listed_leaf_by_leaf() {
        let diff = difference(
            &json!({"a":{"b":1,"c":[1]}}),
            &json!({"a":{"b":2,"c":[1],"d":{}}}),
        );
        assert_eq!(diff, ["a.b: 1 -> 2", "a.d: undefined -> {}"]);
        assert!(difference(&json!({"a":1}), &json!({"a":1})).is_empty());
    }
}
