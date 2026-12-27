//! How full the context of this session is, so a long one can stop where nothing is lost.
use crate::{agent, Value};
use std::{
    env, fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

/// Tokens from which the next clear point ends the session. `DT_CLEAR_ABOVE` replaces it, 0 switches it off.
const CLEAR_ABOVE: u64 = 120_000;
/// The end of a transcript that is searched for the last call. One tool result can be several megabytes.
const TAIL: u64 = 16 * 1024 * 1024;

/// The line that ends the session at a clear point. `None` also when the size is not known: the work goes on.
pub fn clear_line(key: &str) -> Option<String> {
    let limit = match env::var("DT_CLEAR_ABOVE") {
        Ok(limit) => limit.trim().parse().ok()?,
        Err(_) => CLEAR_ABOVE,
    };
    // why: a session without a person (`claude -p`, the SDKs) has nobody who can clear it.
    let entry = env::var("CLAUDE_CODE_ENTRYPOINT").unwrap_or_default();
    if limit == 0 || agent::detect() != "claude" || entry.starts_with("sdk") {
        return None;
    }
    let size = size(&transcript(&agent::session("claude")?)?)?;
    (size > limit).then(|| {
        format!(
            "CLEAR NOW: context {}k tokens, limit {}k. State is saved: ask the user to /clear, then run delivering-tickets {key} again, and end the turn.",
            size / 1000,
            limit / 1000
        )
    })
}

fn transcript(session: &str) -> Option<PathBuf> {
    if session.contains(['/', '\\', '.']) {
        return None;
    }
    let root = env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    let root = root.or_else(|| Some(agent::home().ok()?.join(".claude")))?;
    let name = format!("{session}.jsonl");
    let folders = fs::read_dir(root.join("projects")).ok()?.flatten();
    folders.map(|f| f.path().join(&name)).find(|p| p.is_file())
}

/// What the last call of the main session read: new input and both kinds of cached input.
fn size(file: &Path) -> Option<u64> {
    let mut file = fs::File::open(file).ok()?;
    let start = file.metadata().ok()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut tail = vec![];
    file.read_to_end(&mut tail).ok()?;
    let tail = String::from_utf8_lossy(&tail);
    // After a compaction the calls before it say nothing about the context now.
    let lines = tail.lines().rev();
    let lines = lines.take_while(|l| !l.contains(r#""subtype":"compact_boundary""#));
    lines.filter(|l| l.contains(r#""usage""#)).find_map(|line| {
        let call: Value = serde_json::from_str(line).ok()?;
        if call["type"] != "assistant" || call["isSidechain"] == true {
            return None;
        }
        let usage = &call["message"]["usage"];
        let read = |field: &str| usage[field].as_u64();
        let cached = ["cache_read_input_tokens", "cache_creation_input_tokens"];
        let cached: u64 = cached.iter().filter_map(|field| read(field)).sum();
        // An error message of the program itself is recorded as a call of 0 tokens.
        Some(read("input_tokens")? + cached).filter(|n| *n > 0)
    })
}
