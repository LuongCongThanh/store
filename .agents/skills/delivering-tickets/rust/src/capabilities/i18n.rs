//! Every key the ticket added to any locale file exists in every locale file with a non-empty string. Locale files
//! often differ before any ticket, so only the keys added since the base are checked.
use crate::{config, read_json, scope::git, state::items, Args, Output, Value};
use std::{
    collections::{BTreeSet, HashMap},
    path::Path,
};

fn flatten(node: &Value, prefix: &str, out: &mut HashMap<String, Value>) {
    for (name, value) in node.as_object().into_iter().flatten() {
        if value.is_object() {
            flatten(value, &format!("{prefix}{name}."), out)
        } else {
            out.insert(format!("{prefix}{name}"), value.clone());
        }
    }
}
fn keys(node: &Value) -> HashMap<String, Value> {
    let mut out = HashMap::new();
    flatten(node, "", &mut out);
    out
}

pub fn run(cfg: &Value, a: &Args) -> Output {
    let own = &cfg["capabilities"]["i18n"]["files"];
    let files: Vec<_> = if own.is_null() {
        config::strings(cfg, "/localePaths")
    } else {
        items(own).iter().filter_map(Value::as_str).collect()
    };
    if files.is_empty() {
        return Ok((
            1,
            "I18N RED: no locale files (capabilities.i18n.files or localePaths)".into(),
        ));
    }
    let other: Vec<_> = files
        .iter()
        .copied()
        .filter(|f| !f.to_lowercase().ends_with(".json"))
        .collect();
    if !other.is_empty() {
        return Ok((1, format!("I18N RED: only JSON locale files are supported here ({}); set capabilities.i18n.check to the project's tool", other.join(", "))));
    }
    let base = match a.get("since") {
        "" => super::ticket_base(cfg),
        since => Some(since.to_string()),
    };
    let mut added = BTreeSet::new();
    let mut current = vec![];
    for file in &files {
        let now = keys(&read_json(Path::new(file))?.unwrap_or(Value::Null));
        let old = base
            .as_ref()
            .and_then(|r| git(&["show", &format!("{r}:{file}")]).ok());
        let old = match old {
            Some(text) => serde_json::from_str(&text)
                .map_err(|_| format!("Invalid JSON in {file} at the ticket's base"))?,
            None => Value::Null,
        };
        let old = keys(&old);
        added.extend(now.keys().filter(|k| !old.contains_key(*k)).cloned());
        current.push((file, now));
    }
    let mut lines = vec![];
    for key in &added {
        for (file, now) in &current {
            match now.get(key) {
                None => lines.push(format!("FAIL i18n: {key}: missing in {file}")),
                Some(Value::String(s)) if !s.trim().is_empty() => {}
                Some(_) => lines.push(format!("FAIL i18n: {key}: empty in {file}")),
            }
        }
    }
    let red = !lines.is_empty();
    lines.push(if red {
        "I18N RED".into()
    } else {
        let since = base.as_deref().unwrap_or("nothing");
        format!(
            "I18N OK ({} keys added since {since} · {} locale files)",
            added.len(),
            files.len()
        )
    });
    Ok((red.into(), lines.join("\n")))
}
