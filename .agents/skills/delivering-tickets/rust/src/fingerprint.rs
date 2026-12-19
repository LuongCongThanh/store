use crate::{project::atomic, read_json, Output, Ticket};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

fn walk(dir: &Path, base: &Path, files: &mut BTreeSet<String>) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let item = entry.map_err(|e| e.to_string())?;
        let path = item.path();
        if item.file_type().map_err(|e| e.to_string())?.is_symlink() {
            return Err(format!("Unsupported mockup symlink: {}", path.display()));
        }
        if path.is_dir() {
            walk(&path, base, files)?
        } else {
            files.insert(
                path.strip_prefix(base)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    Ok(())
}
pub fn run(ticket: &Ticket, update: bool) -> Output {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let dir = ticket.file.parent().unwrap();
    let manifest = dir.join("source-fingerprints.json");
    let mut files = BTreeSet::new();
    if let Some(sources) = ticket.data["sources"].as_object() {
        for source in sources.values() {
            if let Some(file) = source["snapshot"].as_str().filter(|s| !s.is_empty()) {
                files.insert(file.replace(std::path::MAIN_SEPARATOR, "/"));
            }
        }
    }
    walk(&dir.join("sources/mockups"), &cwd, &mut files)?;
    let mut current = json!({});
    let mut missing = vec![];
    for name in &files {
        let hash = match fs::File::open(name) {
            Ok(mut file) => {
                let mut digest = Sha256::new();
                std::io::copy(&mut file, &mut digest).map_err(|e| e.to_string())?;
                Value::String(format!("{:x}", digest.finalize()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                missing.push(name);
                Value::Null
            }
            Err(e) => return Err(e.to_string()),
        };
        current[name] = hash;
    }
    let count = files.len();
    if update {
        if !missing.is_empty() {
            return Ok((
                1,
                missing
                    .iter()
                    .map(|f| format!("FAIL fingerprint: declared snapshot missing {f}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ));
        }
        atomic(&manifest, &current)?;
        return Ok((0, format!("FINGERPRINT UPDATED ({count} files)")));
    }
    let Some(old) = read_json(&manifest)? else {
        return Ok((
            1,
            "FINGERPRINT FAIL: no source-fingerprints.json; run --update after saving sources"
                .into(),
        ));
    };
    let stored = old.as_object().ok_or("Invalid fingerprint manifest")?;
    let mut lines = vec![];
    for (kind, added) in [("added", true), ("changed", false)] {
        for f in &files {
            if !current[f].is_null() && stored.contains_key(f) != added && old[f] != current[f] {
                lines.push(format!("FAIL fingerprint: {kind} {f}"))
            }
        }
    }
    for f in stored.keys().filter(|f| !files.contains(*f)) {
        lines.push(format!("FAIL fingerprint: removed {f}"))
    }
    for f in missing {
        lines.push(format!("FAIL fingerprint: missing {f}"))
    }
    if lines.is_empty() {
        return Ok((0, format!("FINGERPRINT OK ({count} files)")));
    }
    lines.push("FINGERPRINT FAIL".into());
    Ok((1, lines.join("\n")))
}
