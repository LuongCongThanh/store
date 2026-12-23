use crate::{read_json, scope, ship, Output, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::PathBuf};

pub fn files(cfg: &Value, s: &Value, key: &str) -> Result<Vec<String>, String> {
    let mut files = scope::changed("")?;
    files.extend(ship::committed(cfg, s, key));
    files.sort();
    files.dedup();
    let folders = scope::ticket_folders(cfg, key);
    let queue = crate::config::normalize(crate::config::string(cfg, "/paths/retroQueue"));
    // why: status and result notes in the ticket's own file are records, not tested input;
    // its AC changes go through the source check (fashion-store-cms retro 2).
    let ticket = scope::ticket_file(s);
    files.retain(|f| *f != queue && *f != ticket && !folders.iter().any(|p| f.starts_with(p)));
    Ok(files)
}

pub fn fingerprint(cfg: &Value, files: &[String]) -> Result<String, String> {
    let mut hash = Sha256::new();
    hash.update(cfg.to_string());
    for file in files {
        hash.update([0]);
        hash.update(file.as_bytes());
        match fs::symlink_metadata(file) {
            Ok(m) if m.is_file() => {
                hash.update([1]);
                let mut input = fs::File::open(file).map_err(|e| e.to_string())?;
                std::io::copy(&mut input, &mut hash).map_err(|e| e.to_string())?;
            }
            Ok(m) if m.is_symlink() => {
                hash.update([2]);
                hash.update(
                    fs::read_link(file)
                        .map_err(|e| e.to_string())?
                        .as_os_str()
                        .as_encoded_bytes(),
                );
            }
            Ok(_) => hash.update([3]),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => hash.update([4]),
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub fn path(cfg: &Value, key: &str) -> PathBuf {
    PathBuf::from(&scope::directories(cfg, key)[1]).join("verification.json")
}

pub fn save(cfg: &Value, key: &str, v: &Value) -> Result<(), String> {
    let dest = path(cfg, key);
    let mut tmp =
        tempfile::NamedTempFile::new_in(dest.parent().unwrap()).map_err(|e| e.to_string())?;
    writeln!(tmp, "{v:#}").map_err(|e| e.to_string())?;
    tmp.persist(dest).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn summary_hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.replace("\r\n", "\n")))
}

pub fn check(cfg: &Value, s: &Value, key: &str) -> Output {
    let Some(v) = read_json(&path(cfg, key))? else {
        return Ok((1, "NOT_RUN: run the full verify gate".into()));
    };
    if v["fingerprint"] != fingerprint(cfg, &files(cfg, s, key)?)? {
        return Ok((1, "STALE: changed inputs, rerun verify".into()));
    }
    let checks = crate::state::items(&v["checks"]);
    if !checks
        .iter()
        .any(|r| r["name"] == "ac-trace" && r["status"] == "PASS")
        || !checks.iter().all(|r| {
            matches!(r["status"].as_str(), Some("PASS" | "N/A"))
                || (r["required"] == false && r["status"] == "NOT_RUN")
        })
    {
        return Ok((
            1,
            "Verification incomplete: inspect verification.json".into(),
        ));
    }
    let summary = path(cfg, key)
        .with_file_name("logs")
        .join("gate/verify/summary.md");
    if !fs::read_to_string(summary).is_ok_and(|text| v["summaryHash"] == summary_hash(&text)) {
        return Ok((1, "Missing or changed verify summary: rerun verify".into()));
    }
    Ok((0, "VERIFICATION OK".into()))
}
