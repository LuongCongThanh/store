use crate::{state::items, Value};
use serde_json::json;
use std::{
    collections::{BTreeMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
};

pub const AGENTS: [&str; 3] = ["claude", "codex", "copilot"];
fn var(k: &str) -> Option<String> {
    env::var(k).ok().filter(|s| !s.is_empty())
}
pub fn detect() -> String {
    if let Some(v) = var("DT_AGENT").filter(|v| AGENTS.contains(&v.as_str())) {
        return v;
    }
    let has = |prefix: &str| env::vars_os().any(|(k, _)| k.to_string_lossy().starts_with(prefix));
    if [
        "CLAUDECODE",
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_CODE_ENTRYPOINT",
    ]
    .iter()
    .any(|k| var(k).is_some())
    {
        "claude"
    } else if has("CODEX_") {
        "codex"
    } else if has("COPILOT_") || has("GITHUB_COPILOT") {
        "copilot"
    } else {
        "unknown"
    }
    .into()
}
pub fn session(agent: &str) -> Option<String> {
    var("DT_SESSION_ID").or_else(|| match agent {
        "claude" => var("CLAUDE_CODE_SESSION_ID"),
        "codex" => var("CODEX_SESSION_ID").or_else(|| var("CODEX_THREAD_ID")),
        "copilot" => var("COPILOT_SESSION_ID"),
        _ => None,
    })
}
pub fn mark(s: &mut Value, agent: &str, at: &str) -> Result<bool, String> {
    if agent == "unknown" {
        return Ok(false);
    }
    let Some(id) = session(agent) else {
        return Ok(false);
    };
    if s["sessions"].is_null() {
        s["sessions"] = json!([])
    }
    let sessions = s["sessions"]
        .as_array_mut()
        .ok_or("sessions must be an array")?;
    // The last entry is the active session, including after A -> B -> A.
    if let Some(i) = sessions
        .iter()
        .position(|x| x["id"] == id && x["agent"] == agent)
    {
        if i + 1 == sessions.len() {
            return Ok(false);
        }
        let existing = sessions.remove(i);
        sessions.push(existing);
    } else {
        sessions.push(json!({"id":id,"agent":agent,"since":at}));
    }
    Ok(true)
}
/// Skills by name under a folder: the frontmatter `name` of each SKILL.md, else its folder name.
pub fn skills_in(dir: &Path) -> BTreeMap<String, PathBuf> {
    let mut found = BTreeMap::new();
    scan(dir, 0, &mut HashSet::new(), &mut |name, path| {
        found
            .entry(name.to_owned())
            .or_insert_with(|| path.to_owned());
    });
    found
}
fn scan(dir: &Path, depth: u8, seen: &mut HashSet<PathBuf>, found: &mut impl FnMut(&str, &Path)) {
    let Ok(canonical) = dir.canonicalize() else {
        return;
    };
    if !seen.insert(canonical) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        if name == "SKILL.md" {
            let Ok(body) = fs::read_to_string(path) else {
                continue;
            };
            let skill = frontmatter(&body, "name")
                .or_else(|| dir.file_name()?.to_str())
                .unwrap_or("");
            // A plugin may publish a skill as "<plugin>:<name>"; the flow only needs the bare name.
            let skill = skill.rsplit(':').next().unwrap_or("");
            found(skill, dir);
        } else if depth < 7 && name != ".git" && name != "node_modules" && path.is_dir() {
            scan(&path, depth + 1, seen, found)
        }
    }
}
pub fn frontmatter<'a>(body: &'a str, field: &str) -> Option<&'a str> {
    let mut lines = body.lines();
    (lines.next() == Some("---")).then_some(())?;
    let value = lines
        .take_while(|l| *l != "---")
        .find_map(|l| l.strip_prefix(field)?.strip_prefix(':'))?;
    Some(value.trim().trim_matches(['\'', '"']))
}
pub fn home() -> Result<PathBuf, String> {
    var("DT_HOME")
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .ok_or_else(|| "Missing home directory".into())
}
/// The companions the flow needs: the first column of the table in reference/companion-skills.md.
pub fn required(root: &Path) -> Result<Vec<String>, String> {
    let doc = fs::read_to_string(root.join("reference/companion-skills.md"))
        .map_err(|e| e.to_string())?;
    let required: Vec<_> = doc
        .lines()
        .skip_while(|l| !l.starts_with("| Skill"))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .filter_map(|l| Some(l.split('|').nth(1)?.split('`').nth(1)?.into()))
        .collect();
    if required.is_empty() {
        return Err("Missing companion skill table".into());
    }
    Ok(required)
}
pub struct Companions {
    pub lines: Vec<String>,
    pub missing: Vec<String>,
    /// No skill folder exists at all, so `missing` lists everything although nothing was searched.
    pub unverified: bool,
}
/// The companions `agent` finds in its user folders under `home` and its project folders under `project`.
pub fn companions(
    root: &Path,
    cfg: &Value,
    agent: &str,
    home: &Path,
    project: &Path,
) -> Result<Companions, String> {
    let required = required(root)?;
    let dirs = roots(cfg, agent, home, project);
    let mut found = HashSet::new();
    let mut seen = HashSet::new();
    for dir in dirs {
        scan(&dir, 0, &mut seen, &mut |name, _| {
            found.insert(name.to_owned());
        })
    }
    let unverified = seen.is_empty();
    let count = required.len();
    let missing: Vec<_> = required
        .into_iter()
        .filter(|n| !found.contains(n))
        .collect();
    let lines = if unverified {
        vec![format!(
            "COMPANION UNVERIFIED: no skill folder found for agent {agent}"
        )]
    } else if missing.is_empty() {
        vec![format!("COMPANIONS OK ({count})")]
    } else {
        missing
            .iter()
            .map(|n| format!("COMPANION MISSING {n}"))
            .collect()
    };
    Ok(Companions {
        lines,
        missing,
        unverified,
    })
}

fn roots(cfg: &Value, agent: &str, home: &Path, project: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![];
    for name in AGENTS {
        if name != agent && agent != "unknown" {
            continue;
        }
        let (user, own): (&[&str], &[&str]) = match name {
            "claude" => (&[".claude/skills", ".claude/plugins"], &[".claude/skills"]),
            "codex" => (
                &[".agents/skills", ".codex/skills", ".codex/plugins"],
                &[".agents/skills"],
            ),
            _ => (
                &[
                    ".copilot/skills",
                    ".agents/skills",
                    ".copilot/plugins",
                    ".copilot/installed-plugins",
                ],
                &[".github/skills", ".agents/skills", ".claude/skills"],
            ),
        };
        dirs.extend(user.iter().map(|p| home.join(p)));
        dirs.extend(own.iter().map(|p| project.join(p)));
        for extra in items(&cfg["companions"]["roots"][name])
            .iter()
            .filter_map(Value::as_str)
        {
            let in_home = extra
                .strip_prefix("~/")
                .or_else(|| extra.strip_prefix("~\\"));
            dirs.push(in_home.map_or_else(|| project.join(extra), |p| home.join(p)));
        }
    }
    dirs
}

pub fn selected(a: &crate::Args) -> Result<String, String> {
    match a.get("agent") {
        "" => Ok(detect()),
        v if AGENTS.contains(&v) => Ok(v.into()),
        _ => Err("--agent must be one of claude | codex | copilot".into()),
    }
}

pub const UNKNOWN: &str = "AGENT unknown: pass --agent claude|codex|copilot or set DT_AGENT";

/// Resolve a companion only when its step runs. A plugin and a direct install
/// can expose different versions under the same name.
pub fn resolve(root: &Path, cfg: &Value, agent: &str, name: &str) -> crate::Output {
    use sha2::{Digest, Sha256};
    if agent == "unknown" {
        return Ok((1, UNKNOWN.into()));
    }
    let home = home()?;
    if name.is_empty() {
        let inventory = companions(root, cfg, agent, &home, Path::new(""))?;
        return Ok((
            (inventory.unverified || !inventory.missing.is_empty()).into(),
            inventory.lines.join("\n"),
        ));
    }
    let lock = crate::read_json(&root.join("config/companions.lock.json"))?
        .ok_or("Missing companion lock")?;
    let pin = &lock["skills"][name];
    let expected = pin["sha256"]
        .as_str()
        .ok_or_else(|| format!("Unknown companion {name}"))?;
    let mut dirs = roots(cfg, agent, &home, Path::new(""));
    // A verified file can be read directly even when the host has registered
    // another version. Keep native tool inventory separate from resolution.
    if agent == "claude" {
        dirs.extend([home.join(".agents/skills"), PathBuf::from(".agents/skills")]);
    }
    let mut drift = false;
    let mut check = |path: &Path| {
        let file = path.join("SKILL.md");
        let body = fs::read_to_string(&file).ok()?;
        let actual = format!(
            "{:x}",
            Sha256::digest(body.replace("\r\n", "\n").as_bytes())
        );
        if actual == expected {
            Some(format!(
                "READ {}",
                file.display().to_string().replace('\\', "/")
            ))
        } else {
            drift = true;
            None
        }
    };
    // Fast path for standard layouts. Scan nested plugins only on a miss.
    for dir in &dirs {
        if let Some(line) = check(&dir.join(name)) {
            return Ok((0, line));
        }
    }
    let mut seen = HashSet::new();
    for dir in dirs {
        let mut matched = None;
        scan(&dir, 0, &mut seen, &mut |skill, path| {
            if skill == name && matched.is_none() {
                matched = check(path);
            }
        });
        if let Some(line) = matched {
            return Ok((0, line));
        }
    }
    let issue = if drift {
        "DRIFT"
    } else if seen.is_empty() {
        "UNVERIFIED"
    } else {
        "MISSING"
    };
    Ok((
        1,
        format!(
            "COMPANION {issue} {name} (expected {})\n{}",
            pin["revision"],
            crate::read_line(root, "reference/companion-skills.md")
        ),
    ))
}
