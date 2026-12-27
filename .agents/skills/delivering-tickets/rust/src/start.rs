use crate::{
    agent, config, fingerprint, read_line, ship, skill_root,
    state::{self, items, printable, text},
    workflow::phase_file,
    Args, Output, Ticket, Value,
};
use chrono::{DateTime, SecondsFormat, Utc};
use std::{path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let result = Command::new("git").args(args).output().ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim().into())
}
fn history(cfg: &Value, s: &Value, key: &str, out: &mut Vec<String>, errors: &mut Vec<String>) {
    let mut stale = vec![];
    for commit in items(&s["commits"]) {
        let Some(sha) = commit["sha"].as_str().filter(|sha| !sha.is_empty()) else {
            continue;
        };
        match ship::on_head(cfg, commit, key) {
            None => stale.push(sha),
            Some(now) if now != sha => out.push(format!("COMMIT MOVED {sha} -> {now}")),
            _ => {}
        }
    }
    let pattern = format!(
        "{}([^A-Za-z0-9-]|$)",
        regex::escape(key).replace("\\-", "-").replace("\\#", "#")
    );
    if !stale.is_empty() {
        let log = git(&[
            "log",
            "-E",
            &format!("--grep={pattern}"),
            "--format=%h %s",
            "-5",
            "HEAD",
        ])
        .unwrap_or_default();
        let list = if log.is_empty() {
            "none".into()
        } else {
            log.lines().collect::<Vec<_>>().join(" | ")
        };
        errors.push(format!(
            "COMMITS STALE {} not on HEAD (history rewritten); {key} commits on HEAD: {list}",
            stale.join(", ")
        ));
    }
    if matches!(text(&s["phase"]), "spec" | "plan" | "g1") {
        if let Some(branch) = s["branch"].as_str().filter(|b| !b.is_empty()) {
            let remote = format!("origin/{branch}");
            if let Some(log) = git(&[
                "log",
                "-E",
                &format!("--grep=^{pattern}"),
                "--format=%h",
                "-5",
                &remote,
            ])
            .filter(|l| !l.is_empty())
            {
                errors.push(format!(
                    "STATE MISMATCH phase {} but {key} commits are on {remote}: {}",
                    text(&s["phase"]),
                    log.lines().collect::<Vec<_>>().join(", ")
                ));
            }
        }
    }
}
/// The project's recorded traps: a fresh session or a sub-agent opens them only when they are named.
/// Ticket files left uncommitted by another ticket: they follow every branch switch and end up in
/// the wrong commit. Shared files directly in a root (the retro queue) and nested roots stay out.
fn strays(cfg: &Value, key: &str) -> Option<String> {
    let roots: Vec<String> = ["/paths/tickets", "/paths/state", "/paths/evidence"]
        .iter()
        .filter_map(|p| config::folder(cfg, p))
        .collect();
    let configured: Vec<String> = cfg["paths"]
        .as_object()
        .map(|o| {
            o.values()
                .filter_map(Value::as_str)
                .map(|v| config::normalize(v).trim_end_matches('/').to_owned())
                .collect()
        })
        .unwrap_or_default();
    let mut args = vec!["status", "--porcelain", "-z", "--untracked-files=all", "--"];
    args.extend(roots.iter().map(String::as_str));
    let status = git(&args)?;
    let mut found = vec![];
    let mut entries = status.split_terminator('\0');
    while let Some(entry) = entries.next() {
        if entry.starts_with(['R', 'C']) {
            entries.next(); // the old path of a rename or copy
        }
        let Some(path) = entry.get(3..) else { continue };
        let Some(root) = roots
            .iter()
            .filter(|r| path.starts_with(r.as_str()))
            .max_by_key(|r| r.len())
        else {
            continue;
        };
        let Some((owner, _)) = path[root.len()..].split_once('/') else {
            continue;
        };
        let folder = format!("{root}{owner}");
        if owner.eq_ignore_ascii_case(key) || configured.iter().any(|c| c.starts_with(&folder)) {
            continue;
        }
        found.push(path.to_owned());
    }
    found.sort();
    (!found.is_empty()).then(|| {
        let more = found.len().saturating_sub(5);
        let mut list = found.into_iter().take(5).collect::<Vec<_>>().join(", ");
        if more > 0 {
            list.push_str(&format!(" and {more} more"))
        }
        format!("WARN uncommitted files of other tickets: {list}: commit them on their ticket's branch first")
    })
}
fn gotchas(cfg: &Value) -> Vec<String> {
    let dir = config::string(cfg, "/paths/gotchas").trim_end_matches('/');
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".md"))
        .collect();
    names.sort();
    names
        .iter()
        .map(|name| format!("READ {dir}/{name}"))
        .collect()
}
/// The config `docs` entries each phase reads, in the order a phase needs them.
const PHASE_DOCS: &[(&str, &[&str])] = &[
    ("spec", &["domain"]),
    ("respec", &["domain"]),
    ("plan", &["standards", "domain"]),
    ("code", &["standards", "testing", "e2e"]),
    ("test-real", &["testing", "e2e"]),
    ("verify", &["testing", "e2e"]),
    ("review", &["standards", "testing", "e2e"]),
    ("ship", &["ticketFlow", "prTemplate"]),
];
/// `DOCS <entry>: <path>` for each project doc of this phase; a folder lists its markdown files, so the agent opens
/// the ones its work touches instead of all of them.
fn phase_docs(cfg: &Value, phase: &str) -> Vec<String> {
    let names = PHASE_DOCS
        .iter()
        .find(|(p, _)| *p == phase)
        .map_or(&[][..], |(_, names)| names);
    let mut lines = vec![];
    for name in names {
        let value = &cfg["docs"][*name];
        let paths: Vec<&str> = match value {
            Value::String(path) => vec![path.as_str()],
            _ => items(value).iter().filter_map(Value::as_str).collect(),
        };
        for path in paths.into_iter().filter(|p| !p.is_empty()) {
            let dir = Path::new(path);
            lines.push(if dir.is_dir() {
                format!("DOCS {name}: {path} ({})", markdown_files(dir).join(", "))
            } else if dir.is_file() {
                format!("DOCS {name}: {path}")
            } else {
                format!("DOCS {name}: {path} (not found: fix config docs.{name})")
            });
        }
    }
    lines
}
/// The markdown files under `dir`, in sub-folders too, as paths relative to it.
fn markdown_files(dir: &Path) -> Vec<String> {
    let mut found = vec![];
    let mut todo = vec![dir.to_path_buf()];
    while let Some(folder) = todo.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path)
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                if let Ok(rel) = path.strip_prefix(dir) {
                    found.push(rel.to_string_lossy().replace('\\', "/"))
                }
            }
        }
    }
    found.sort();
    found
}
fn source_line(s: &Value) -> Option<String> {
    let sources = s["sources"].as_object()?;
    let mut parts = vec![];
    for (name, source) in sources {
        let version = if !source.is_object() {
            Some(printable(source))
        } else if !source["version"].is_null() {
            Some(printable(&source["version"]))
        } else if !source["updated"].is_null() {
            Some(printable(&source["updated"]))
        } else if let Some(sha) = source["sha256"].as_str() {
            Some(sha.chars().take(12).collect())
        } else {
            source["fetchedAt"].as_str().map(String::from)
        };
        parts.push(match version.filter(|v| !v.is_empty()) {
            Some(v) => format!("{name} {v}"),
            None => name.clone(),
        });
    }
    (!parts.is_empty()).then(|| format!("SOURCES {}", parts.join(" · ")))
}

// why: updating the skill leaves an installed binary behind, and an old binary must not apply old rules to new text.
fn check_release(root: &Path, exe: &str) -> Result<(), String> {
    let file = root.join("SKILL.md");
    let skill = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let own = env!("CARGO_PKG_VERSION");
    match agent::frontmatter(&skill, "version") {
        Some(skill) if skill != own => Err(format!(
            "dt {own} does not match skill {skill}: run \"{exe}\" update (with --project for a skill installed in this project), then start again"
        )),
        _ => Ok(()),
    }
}

/// The tickets under `dir`, down to `depth` folders, whose file or folder name starts with `prefix`.
// why: a ticket is a file (`todo/83-suits.md`) or a folder of its own (`83-suits/83-suits-spec.md`); the files in
// such a folder are that ticket's, never other tickets.
fn ticket_files(dir: &Path, prefix: &str, depth: u8, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if path.is_dir() && !path.is_symlink() {
            if name.starts_with(prefix) {
                out.push(name)
            } else if depth > 0 {
                ticket_files(&path, prefix, depth - 1, out)
            }
        } else if let Some(stem) = name.strip_suffix(".md") {
            if stem.starts_with(prefix) {
                out.push(stem.into())
            }
        }
    }
}
/// The ticket a bare tracker id names (`83` → `83-suits`); `Err` when several tickets start with it.
// why: users name tickets by number, while the state and the ticket file use the slug.
fn resolve_key(cfg: &Value, key: &str) -> Result<String, String> {
    let state = config::folder(cfg, "/paths/state").unwrap_or_default();
    let tickets = config::folder(cfg, "/paths/tickets").unwrap_or_default();
    // An invalid pattern is reported by the config check; the key is then used as given.
    let whole = config::pattern(config::string(cfg, "/git/keyPattern"))
        .ok()
        .and_then(|p| p.find(key))
        .is_some_and(|m| m.range() == (0..key.len()));
    let own = |root: &str, name: &str| Path::new(&format!("{root}{name}")).is_dir();
    if !whole || own(&state, &key.to_lowercase()) || own(&tickets, key) {
        return Ok(key.into());
    }
    let prefix = format!("{}-", key.to_lowercase());
    let mut found: Vec<String> = std::fs::read_dir(if state.is_empty() { "." } else { &state })
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().join("state.json").is_file())
                .map(|e| e.file_name().to_string_lossy().to_lowercase())
                .filter(|name| name.starts_with(&prefix))
                .collect()
        })
        .unwrap_or_default();
    if !tickets.is_empty() {
        ticket_files(Path::new(&tickets), &prefix, 3, &mut found);
    }
    found.sort();
    found.dedup();
    match found.as_slice() {
        [one] => Ok(one.clone()),
        [] => Ok(key.into()),
        many => Err(format!(
            "KEY {key} names several tickets: {}: pass the full key with --key",
            many.join(", ")
        )),
    }
}

pub fn run(key: &str, a: &Args, config: Option<Value>) -> Output {
    let agent = agent::selected(a)?;
    let root = skill_root()?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.display().to_string().replace('\\', "/");
    check_release(&root, &exe)?;
    let command = format!("DT \"{exe}\"");
    let read = |s: &str| read_line(&root, s);
    if agent == "unknown" && config.is_none() {
        return Ok((1, format!("{command}\n{}", agent::UNKNOWN)));
    }
    let Some(cfg) = config else {
        return Ok((
            0,
            format!(
                "{command}\nNO CONFIG delivery.config.json: onboard this project first\n{}",
                read("reference/onboarding.md")
            ),
        ));
    };
    let problems = config::problems(&cfg)?;
    let mut red = !problems.is_empty();
    let mut out = vec![command];
    out.extend(problems.iter().map(|s| format!("CONFIG INVALID {s}")));
    if agent == "unknown" {
        out.push(agent::UNKNOWN.into());
        return Ok((1, out.join("\n")));
    }
    let resolved = match resolve_key(&cfg, key) {
        Ok(found) => found,
        Err(several) => {
            out.push(several);
            return Ok((1, out.join("\n")));
        }
    };
    if resolved != key {
        out.push(format!(
            "KEY {resolved} (from {key}): pass --key {resolved} to every later command"
        ));
    }
    let key = resolved.as_str();
    out.push(format!("AGENT {agent}"));
    out.push(read(&format!("reference/agents/{agent}.md")));
    out.push(read("reference/rules.md"));
    // why: the agent may run this skill instead of the project's own one; the project's rules must reach it anyway.
    match config::string(&cfg, "/paths/overlay") {
        "" => {}
        file if Path::new(file).is_file() => out.push(format!(
            "READ {file} (the project's rules on top of this flow; they win where the two differ)"
        )),
        file => {
            red = true;
            out.push(format!("CONFIG INVALID paths.overlay: {file} not found"))
        }
    }
    out.extend(strays(&cfg, key));
    // why: hooks that run an older dt apply its old rules at commit (ADR 0008); only the user moves the pin.
    out.extend(crate::update::pin_note(Path::new(".")));
    let mut ticket = Ticket::load(key, &cfg)?;
    if ticket.data.is_null() {
        out.push(format!(
            "NO STATE for {key}: phase 1 (story → 1-spec, bug → 1-bug)"
        ));
        out.push(read("phases/1-spec.md"));
        out.extend(phase_docs(&cfg, "spec"));
        return Ok((red.into(), out.join("\n")));
    }
    let now = Utc::now();
    let previous = items(&ticket.data["sessions"])
        .last()
        .and_then(|s| s["agent"].as_str())
        .unwrap_or("")
        .to_owned();
    let handoff = !previous.is_empty() && previous != agent;
    if handoff {
        out.push(format!(
            "HANDOFF {previous} -> {agent}: restore decisions and pending work from disk"
        ));
    }
    // Monitoring must never dirty the commit that CI is testing.
    let publishing = matches!(state::word(&ticket.data["phase"]), "publish" | "done");
    let marked = !publishing
        && agent::mark(
            &mut ticket.data,
            &agent,
            &now.to_rfc3339_opts(SecondsFormat::Millis, true),
        )?;
    let s = &ticket.data;
    // Planned E2E tests have a TC id and are left out by commands.e2eExclude; others need testExclude.
    let unit_accepted = items(&s["acceptedRedTests"])
        .iter()
        .filter_map(|t| t["id"].as_str())
        .any(|id| !id.starts_with("TC-"));
    if unit_accepted && config::command(&cfg, "testExclude").is_none() {
        if let Some((runner, option)) = crate::onboard::exclude_option() {
            out.push(format!("CONFIG SUGGEST commands.testExclude ({runner}): {option}: without it the tests in state.acceptedRedTests still turn the slice check red"))
        }
    }
    let phase = text(&s["phase"]);
    let mut issues = state::problems(s, "", cfg["capabilities"]["real-api"]["enabled"] == true);
    issues.extend(state::retro_file(s, &cfg));
    let mut errors: Vec<_> = issues.iter().map(|e| format!("FAIL state: {e}")).collect();
    let branch = match s["branch"].as_str().filter(|b| !b.is_empty()) {
        None => "BRANCH not set yet (phase 1 step 0)".into(),
        Some(expected) => {
            let actual = git(&["branch", "--show-current"]).unwrap_or_default();
            if expected == actual {
                format!("BRANCH OK {actual}")
            } else {
                red = true;
                format!(
                    "BRANCH RED: on {}, state.branch is {expected}",
                    if actual.is_empty() {
                        "(detached)"
                    } else {
                        &actual
                    }
                )
            }
        }
    };
    history(&cfg, s, key, &mut out, &mut errors);
    let slice = if phase == "code" && state::present(&s["currentSlice"]) {
        format!(" slice {}", text(&s["currentSlice"]))
    } else {
        String::new()
    };
    out.push(format!(
        "PHASE {phase} ({}){slice} | next: {}",
        s["mode"].as_str().unwrap_or("mode not set"),
        s["next"].as_str().unwrap_or("-")
    ));
    if !items(&s["blocked"]).is_empty() {
        out.push(format!(
            "BLOCKED {}",
            items(&s["blocked"])
                .iter()
                .map(|x| x["ac"].as_str().unwrap_or(""))
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
    let mut open = false;
    for slice in items(&s["slices"]).iter().filter(|s| s["status"] == "code") {
        open = true;
        let age = match slice["startedAt"].as_str() {
            None => "start time unknown".into(),
            Some(ts) => {
                let mins = DateTime::parse_from_rfc3339(ts)
                    .map(|t| {
                        ((now.timestamp_millis() - t.timestamp_millis()) as f64 / 60000.)
                            .round()
                            .to_string()
                    })
                    .unwrap_or_else(|_| "NaN".into());
                format!("started {mins} min ago")
            }
        };
        out.push(format!("SLICE OPEN {} ({age}): check for a sub-agent still working on it before starting another",text(&slice["id"])));
    }
    out.push(
        if issues.is_empty() {
            "STATE OK"
        } else {
            "STATE RED"
        }
        .into(),
    );
    out.push(branch);
    if s.get("deliveryTarget").is_some() {
        if let Ok(target) = state::delivery_target(s) {
            out.push(format!("DELIVERY TARGET {target}"));
        }
    }
    if publishing && matches!(state::delivery_target(s).ok(), Some("push" | "pr")) {
        let cached =
            crate::publication::load(key)?.map_or_else(|| "unknown".into(), |v| v.to_string());
        out.push(format!(
            "PUBLICATION cached {cached} — refresh provider before any write"
        ));
        if state::delivery_target(s)? == "pr" {
            out.push(read("reference/pr-ci.md"));
        }
    }
    out.push(if publishing {
        "SESSION read-only during publication".into()
    } else if agent::session(&agent).is_some() {
        format!(
            "SESSION recorded ({} sessions)",
            items(&s["sessions"]).len()
        )
    } else {
        "WARN no session id from the agent: session not recorded".into()
    });
    if ticket
        .file
        .with_file_name("source-fingerprints.json")
        .exists()
    {
        let (code, result) = fingerprint::run(&ticket, false)?;
        red |= code != 0;
        let mut lines = result.lines();
        if let Some(last) = lines.next_back() {
            out.push(last.into())
        }
        errors.extend(lines.map(String::from));
    }
    if let Some(line) = source_line(s) {
        out.push(line)
    }
    red |= !errors.is_empty();
    if handoff
        || agent::session(&agent).is_none()
        || red
        || open
        || matches!(
            phase,
            "respec" | "blocked" | "g1" | "g2" | "publish" | "done"
        )
    {
        out.push(read("reference/resume.md"))
    }
    if let Some(file) = phase_file(phase, s["type"] == "bug")
        .filter(|_| phase != "done" || s.get("deliveryTarget").is_some())
    {
        out.push(read(file))
    }
    if crate::shell::on_path("auto-dev-routine") {
        out.push("ROUTINE auto-dev-routine".into());
        out.push(read("reference/routine.md"));
    }
    out.extend(phase_docs(&cfg, phase));
    if matches!(phase, "code" | "verify" | "review") {
        out.extend(gotchas(&cfg))
    }
    out.extend(errors);
    if marked {
        ticket.save()?
    }
    Ok((red.into(), out.join("\n")))
}
