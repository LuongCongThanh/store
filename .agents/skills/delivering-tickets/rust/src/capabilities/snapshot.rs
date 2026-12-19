//! The text of a linked document (read through an MCP tool or given by the user) as the ticket's snapshot, recorded in
//! `state.sources.<name>`. Run again with a newer read to see whether the document changed. A changed text goes to a
//! file of its own: respec compares both versions, and a later bug needs the text the ticket was built on.
use crate::{project::Ticket, scope, state::printable, workflow, Args, Output, Value};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, path::Path};

const SHOWN: usize = 40;

fn normalise(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<_> = text
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .collect();
    lines.join("\n").trim().to_string() + "\n"
}
/// Lines only in the old text (-), then only in the new one (+), in order; enough to show the user what moved.
fn line_diff(before: &str, after: &str) -> Vec<String> {
    let only_in = |from: &str, other: &str, sign: char| {
        let mut left: HashMap<&str, usize> = HashMap::new();
        for line in other.split('\n') {
            *left.entry(line).or_default() += 1
        }
        let mut only = vec![];
        for line in from.split('\n').filter(|l| !l.trim().is_empty()) {
            match left.get_mut(line).filter(|n| **n > 0) {
                Some(n) => *n -= 1,
                None => only.push(format!("{sign} {line}")),
            }
        }
        only
    };
    let mut lines = only_in(before, after, '-');
    lines.extend(only_in(after, before, '+'));
    lines
}
/// `<dir><name>-<version>.md`, with the text's hash added when that file holds another text.
fn versioned(dir: &str, name: &str, version: &str, text: &str, sha: &str) -> String {
    let version: String = version
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let path = format!("{dir}{name}-{version}.md");
    match fs::read_to_string(&path) {
        Ok(other) if normalise(&other) != text => format!("{dir}{name}-{version}-{}.md", &sha[..8]),
        _ => path,
    }
}

pub fn run(cfg: &Value, key: &str, a: &Args) -> Output {
    let (name, from) = (a.get("name"), a.get("from"));
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    {
        return Err("--name must be a word (spec, design, api-doc, …)".into());
    }
    let mut ticket = Ticket::load(key, cfg)?;
    if ticket.data.is_null() {
        return Err(format!("Missing state for {key}"));
    }
    if !Path::new(from).is_file() {
        return Err(format!("--from: no file {from}"));
    }
    let text = normalise(&fs::read_to_string(from).map_err(|e| format!("{from}: {e}"))?);
    let saved = ticket.data["sources"][name].clone();
    let saved_version = (!saved["version"].is_null()).then(|| printable(&saved["version"]));
    let given = Some(a.get("version"))
        .filter(|v| !v.is_empty())
        .map(String::from);
    let dir = format!("{}sources/", scope::directories(cfg, key)[1]);
    let mut snapshot = saved["snapshot"]
        .as_str()
        .map_or_else(|| format!("{dir}{name}.md"), String::from);
    let mut lines = vec![];
    let mut changed = true;
    let exists = Path::new(&snapshot).exists();
    if exists {
        let before = fs::read_to_string(&snapshot).map_err(|e| format!("{snapshot}: {e}"))?;
        let diff = line_diff(&normalise(&before), &text);
        changed = !diff.is_empty();
        let or = |v: &Option<String>, other: &str| v.clone().unwrap_or_else(|| other.into());
        if changed {
            let versions = format!("{} -> {}", or(&saved_version, "?"), or(&given, "?"));
            lines.push(format!(
                "SNAPSHOT CHANGED {name} {versions} ({} lines)",
                diff.len()
            ));
            lines.extend(diff.iter().take(SHOWN).map(|l| format!("  {l}")));
        } else {
            let version = saved_version.clone().or_else(|| given.clone());
            lines.push(format!(
                "SNAPSHOT SAME {name} ({})",
                or(&version, "no version")
            ))
        }
    } else {
        lines.push(format!("SNAPSHOT NEW {name}"))
    }
    if a.has("check") {
        return Ok((changed.into(), lines.join("\n")));
    }
    let sha = format!("{:x}", Sha256::digest(&text));
    if exists && changed {
        let version = given.as_deref().unwrap_or(&sha[..12]);
        snapshot = versioned(&dir, name, version, &text, &sha);
    }
    let file = Path::new(&snapshot);
    fs::create_dir_all(file.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    fs::write(file, &text).map_err(|e| format!("{snapshot}: {e}"))?;
    let mut entry = if saved.is_object() { saved } else { json!({}) };
    let kind = match (a.get("kind"), entry["kind"].as_str()) {
        ("", saved) => saved.unwrap_or("file").to_string(),
        (kind, _) => kind.into(),
    };
    entry["kind"] = kind.into();
    if !a.get("url").is_empty() {
        entry["url"] = a.get("url").into()
    }
    let version = given
        .map(Value::from)
        .or_else(|| {
            let old = entry.get("version").filter(|v| !v.is_null());
            old.filter(|_| !(exists && changed)).cloned()
        })
        .unwrap_or_else(|| sha[..12].into());
    let shown = printable(&version);
    entry["version"] = version;
    entry["snapshot"] = snapshot.clone().into();
    entry["sha256"] = sha.into();
    entry["fetchedAt"] = workflow::now().into();
    ticket.data["sources"][name] = entry;
    ticket.save()?;
    lines.push(format!(
        "SAVED {snapshot} (version {shown}); run check-source-fingerprint --key {key} --update"
    ));
    Ok((0, lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_and_added_lines_count_duplicates() {
        assert_eq!(
            line_diff("a\nb\nb\nc", "a\nb\nd\n\n"),
            ["- b", "- c", "+ d"]
        );
        assert!(line_diff("same", "same").is_empty());
        assert_eq!(normalise("\r\n# A  \r\n\tb\t\r\n\r\n"), "# A\n\tb\n");
    }
}
