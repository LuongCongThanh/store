//! Adds the skill's guards to the project: a launcher with a pinned dt version, wired to the project's hook manager
//! (ADR 0003, 0008). The project owns what is written: an existing hook or pin changes only with `--merge` / `--upgrade`.
use crate::{
    config,
    pin::{Pin, LAUNCHER},
    read_json,
    scope::git,
    state::{items, text, word},
    Args, Output, Value,
};
use serde_json::json;
use std::{fs, path::Path};

pub const GIT_HOOKS: [&str; 3] = ["commit-msg", "pre-commit", "pre-push"];
const SETTINGS: &str = ".claude/settings.json";
/// Event, matcher, hook, timeout in seconds.
const CLAUDE_EVENTS: [(&str, Option<&str>, &str, u64); 2] = [
    (
        "PostToolUse",
        Some("Edit|Write|MultiEdit"),
        "track-edits",
        10,
    ),
    ("Stop", None, "verify-on-stop", 600),
];
const LINE_ENDINGS: &str = "dt.sh text eol=lf\ndt.lock text eol=lf\n";

/// What runs the project's git hooks; `at` is its hook folder, or the config file it is set up in.
pub struct Manager {
    pub name: &'static str,
    pub at: String,
    pub manual: bool,
}
pub fn manager() -> Manager {
    let exists = |f: &&str| Path::new(f).exists();
    let found = |name, at: &str, manual| Manager {
        name,
        at: at.into(),
        manual,
    };
    if exists(&".husky") {
        return found("husky", ".husky", false);
    }
    if let Some(file) = ["lefthook.yml", ".lefthook.yml", "lefthook.yaml"]
        .iter()
        .find(|f| exists(f))
    {
        return found("lefthook", file, true);
    }
    if exists(&".pre-commit-config.yaml") {
        return found("pre-commit", ".pre-commit-config.yaml", true);
    }
    let dir = git(&["rev-parse", "--git-path", "hooks"]).unwrap_or_default();
    let dir = if dir.trim().is_empty() {
        ".git/hooks"
    } else {
        dir.trim()
    };
    found("git", &crate::capabilities::relative(dir), false)
}

fn call(hooks: &str, hook: &str) -> String {
    format!("sh \"{hooks}/dt.sh\" hook {hook}")
}
pub fn hook_line(hooks: &str, hook: &str) -> String {
    let args = match hook {
        "commit-msg" => " \"$1\"",
        "pre-push" => " \"$@\"",
        _ => "",
    };
    call(hooks, hook) + args
}
fn runs(text: &str, hooks: &str, hook: &str) -> bool {
    [
        format!("{hooks}/dt.sh\" hook {hook}"),
        format!("{hooks}/dt.sh hook {hook}"),
    ]
    .iter()
    .any(|c| text.contains(c))
}
/// The line that earlier versions of the skill wrote, when the hooks were Node.js scripts.
fn legacy_line(hooks: &str, hook: &str) -> String {
    hook_line(hooks, hook).replace(
        &call(hooks, hook),
        &format!("node \"{hooks}/git/{hook}.mjs\""),
    )
}
fn snippet(manager: &Manager, hooks: &str, missing: &[&str]) -> String {
    let lefthook = |hook: &&str| {
        let (args, more) = match *hook {
            "commit-msg" => (" {1}", ""),
            "pre-push" => ("", "\n      use_stdin: true"),
            _ => ("", ""),
        };
        format!(
            "{hook}:\n  commands:\n    delivery-{hook}:\n      run: {}{args}{more}",
            call(hooks, hook)
        )
    };
    let pre_commit = |hook: &&str| {
        let file = *hook == "commit-msg";
        format!("      - id: delivery-{hook}\n        name: delivery {hook}\n        entry: {}\n        language: system\n        stages: [{hook}]\n        pass_filenames: {file}\n        always_run: true", call(hooks, hook))
    };
    if manager.name == "lefthook" {
        return missing.iter().map(lefthook).collect::<Vec<_>>().join("\n");
    }
    let list: Vec<_> = missing.iter().map(pre_commit).collect();
    format!("repos:\n  - repo: local\n    hooks:\n{}", list.join("\n"))
}

#[derive(PartialEq, Debug)]
pub enum Status {
    New,
    Done,
    /// Exists with other content: the text says what.
    Overlap(String),
    Legacy,
}
pub enum Action {
    /// File, content, and what an upgrade would replace it with when it exists and differs.
    Copy {
        file: String,
        text: String,
        status: Status,
    },
    Wire {
        file: String,
        line: String,
        old: String,
        status: Status,
        before: String,
    },
    Settings {
        event: &'static str,
        matcher: Option<&'static str>,
        command: String,
        old: String,
        timeout: u64,
        status: Status,
    },
    Manual {
        file: String,
        snippet: String,
        missing: Vec<String>,
        wired: Vec<String>,
    },
    Skip(String),
}
pub struct Plan {
    pub hooks: String,
    pub manager: Manager,
    pub actions: Vec<Action>,
}
fn read(file: &str) -> Result<Option<String>, String> {
    if !Path::new(file).exists() {
        return Ok(None);
    }
    fs::read_to_string(file)
        .map(Some)
        .map_err(|e| format!("{file}: {e}"))
}

pub fn plan(cfg: &Value, guards: &[&str], agents: &[&str]) -> Result<Plan, String> {
    let hooks = config::string(cfg, "/paths/hooks").replace('\\', "/");
    let hooks = hooks.trim_end_matches('/').to_string();
    let manager = manager();
    let mut actions = vec![];
    let own = Pin::own()?;
    if !guards.is_empty() || agents.contains(&"claude") {
        let mut copy = |name: &str, text: String, status: Status| {
            actions.push(Action::Copy {
                file: format!("{hooks}/{name}"),
                text,
                status,
            })
        };
        let compare = |name: &str, text: &str| -> Result<Status, String> {
            Ok(match read(&format!("{hooks}/{name}"))? {
                None => Status::New,
                Some(t) if t.replace('\r', "") == text => Status::Done,
                Some(_) => Status::Overlap("differs from this version of the skill".into()),
            })
        };
        copy(
            "dt.sh",
            LAUNCHER.replace('\r', ""),
            compare("dt.sh", &LAUNCHER.replace('\r', ""))?,
        );
        let mut pin = own.clone();
        let mut status = Status::New;
        if let Some(text) = read(&format!("{hooks}/dt.lock"))? {
            let existing = Pin::parse(&text);
            pin = existing.upgraded(&own);
            status = if pin == existing {
                Status::Done
            } else {
                Status::Overlap(format!(
                    "pins dt {}, this is dt {} for {}",
                    existing.version,
                    own.version,
                    crate::pin::target()
                ))
            };
        }
        copy("dt.lock", pin.render(), status);
        let status = match read(&format!("{hooks}/.gitattributes"))? {
            None => Status::New,
            Some(_) => Status::Done,
        };
        copy(".gitattributes", LINE_ENDINGS.into(), status);
    }
    if manager.manual && !guards.is_empty() {
        let text = read(&manager.at)?.unwrap_or_default();
        let (wired, missing): (Vec<&str>, Vec<&str>) =
            guards.iter().partition(|hook| runs(&text, &hooks, hook));
        let own = |list: &[&str]| list.iter().map(|h| h.to_string()).collect();
        actions.push(Action::Manual {
            file: manager.at.clone(),
            snippet: snippet(&manager, &hooks, &missing),
            missing: own(&missing),
            wired: own(&wired),
        })
    } else {
        for hook in guards {
            let file = format!("{}/{hook}", manager.at);
            let before = read(&file)?;
            let status = match &before {
                None => Status::New,
                Some(t) if runs(t, &hooks, hook) => Status::Done,
                Some(t) if t.contains(&format!("{hooks}/git/{hook}.mjs")) => Status::Legacy,
                Some(_) => Status::Overlap("the project already has this hook".into()),
            };
            actions.push(Action::Wire {
                file,
                line: hook_line(&hooks, hook),
                old: legacy_line(&hooks, hook),
                status,
                before: before.unwrap_or_default(),
            })
        }
    }
    for agent in agents {
        if *agent != "claude" {
            actions.push(Action::Skip(format!(
                "{agent} agent hooks are not supported (guards run as git hooks, ADR 0003)"
            )));
            continue;
        }
        let settings = read_json(Path::new(SETTINGS))?.unwrap_or(Value::Null);
        for (event, matcher, hook, timeout) in CLAUDE_EVENTS {
            let groups = items(&settings["hooks"][event]);
            let existing: Vec<_> = groups
                .iter()
                .flat_map(|g| items(&g["hooks"]))
                .map(|h| word(&h["command"]))
                .collect();
            let status = if existing.iter().any(|c| runs(c, &hooks, hook)) {
                Status::Done
            } else if existing
                .iter()
                .any(|c| c.contains(&format!("{hooks}/claude/{hook}.mjs")))
            {
                Status::Legacy
            } else if existing.is_empty() {
                Status::New
            } else {
                Status::Overlap(format!("the project already runs {}", existing.join(" | ")))
            };
            let root = format!("$CLAUDE_PROJECT_DIR/{hooks}");
            let old = format!("node \"{root}/claude/{hook}.mjs\"");
            actions.push(Action::Settings {
                event,
                matcher,
                command: call(&root, hook),
                old,
                timeout,
                status,
            })
        }
    }
    Ok(Plan {
        hooks,
        manager,
        actions,
    })
}

fn write(file: &str, text: &str, executable: bool) -> Result<(), String> {
    let path = Path::new(file);
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)
        .and_then(|()| fs::write(path, text))
        .map_err(|e| format!("{file}: {e}"))?;
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{file}: {e}"))?;
    }
    let _ = executable;
    Ok(())
}
/// Replace the command `old`, or add an entry when it is not there.
fn write_settings(
    event: &str,
    matcher: Option<&str>,
    command: &str,
    old: &str,
    timeout: u64,
) -> Result<(), String> {
    let mut settings = read_json(Path::new(SETTINGS))?.unwrap_or_else(|| json!({}));
    let wrong = || format!("{SETTINGS}: unexpected shape of hooks.{event}");
    let groups = settings
        .as_object_mut()
        .ok_or_else(wrong)?
        .entry("hooks")
        .or_insert(json!({}))
        .as_object_mut()
        .ok_or_else(wrong)?
        .entry(event)
        .or_insert(json!([]))
        .as_array_mut()
        .ok_or_else(wrong)?;
    let mut replaced = false;
    for entry in groups
        .iter_mut()
        .filter_map(|g| g["hooks"].as_array_mut())
        .flatten()
    {
        if entry["command"] == old {
            entry["command"] = command.into();
            replaced = true;
        }
    }
    if !replaced {
        let mut entry =
            json!({"hooks": [{"type": "command", "command": command, "timeout": timeout}]});
        if let Some(matcher) = matcher {
            entry["matcher"] = matcher.into();
        }
        groups.push(entry);
    }
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())? + "\n";
    write(SETTINGS, &text, false)
}

struct Apply {
    write: bool,
    merge: bool,
    upgrade: bool,
    written: usize,
    pending: usize,
    lines: Vec<String>,
}
impl Apply {
    /// One change: performed and reported in the past tense with `--write`, else only announced.
    fn change(
        &mut self,
        plan: &str,
        done: &str,
        what: String,
        apply: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        if self.write {
            apply()?;
            self.written += 1;
        }
        self.lines
            .push(format!("{} {what}", if self.write { done } else { plan }));
        Ok(())
    }
    fn wait(&mut self, line: String) {
        self.pending += 1;
        self.lines.push(line)
    }
    fn run(&mut self, plan: &Plan) -> Result<(), String> {
        for action in &plan.actions {
            match action {
                Action::Copy { file, text, status } => match status {
                    Status::Done => self.lines.push(format!("SAME {file}")),
                    Status::Overlap(_) if self.upgrade => {
                        self.change("UPGRADE", "UPGRADED", file.clone(), || {
                            write(file, text, false)
                        })?
                    }
                    Status::Overlap(why) => self
                        .lines
                        .push(format!("KEEP {file} ({why}): --upgrade replaces it")),
                    _ => {
                        self.change("COPY", "COPIED", file.clone(), || write(file, text, false))?
                    }
                },
                Action::Wire {
                    file,
                    line,
                    old,
                    status,
                    before,
                } => {
                    let exact = before.lines().any(|l| l.trim_end() == old);
                    match status {
                        Status::Done => self.lines.push(format!("WIRED {file}")),
                        Status::New => self.change("CREATE", "CREATED", format!("{file} ({}): {line}", plan.manager.name), || {
                            write(file, &format!("#!/usr/bin/env sh\n{line}\n"), true)
                        })?,
                        Status::Legacy if self.upgrade && exact => {
                            self.change("REPLACE", "REPLACED", format!("the Node.js line of {file}: {line}"), || write(file, &before.replace(old, line), true))?
                        }
                        Status::Legacy if exact => self.wait(format!("LEGACY {file}: it runs the old Node.js hook; --upgrade replaces that line")),
                        Status::Legacy => self.wait(format!("LEGACY {file}: it runs the old Node.js hook in an edited line; replace that line by hand with: {line}")),
                        Status::Overlap(_) if self.merge => self.change("APPEND", "APPENDED", format!("to {file}: {line}"), || {
                            write(file, &format!("{}\n{line}\n", before.trim_end()), true)
                        })?,
                        Status::Overlap(why) => self.wait(format!("OVERLAP {file}: {why}. Compare it with hook-templates/HOOKS.md; to add the skill's check next to it: --merge")),
                    }
                }
                Action::Settings {
                    event,
                    matcher,
                    command,
                    old,
                    timeout,
                    status,
                } => {
                    let what = format!("{SETTINGS} {event}");
                    let apply = || write_settings(event, *matcher, command, old, *timeout);
                    match status {
                        Status::Done => self.lines.push(format!("WIRED {what}")),
                        Status::Legacy if self.upgrade => self.change("REPLACE", "REPLACED", format!("the Node.js command of {what}: {command}"), apply)?,
                        Status::Legacy => self.wait(format!("LEGACY {what}: it runs the old Node.js hook; --upgrade replaces that command")),
                        Status::Overlap(why) if !self.merge => self.wait(format!("OVERLAP {what}: {why}. Compare; to add the skill's hook next to it: --merge")),
                        _ => self.change("ADD", "ADDED", format!("{what}: {command}"), apply)?,
                    }
                }
                Action::Manual {
                    file,
                    snippet,
                    missing,
                    wired,
                } => {
                    self.lines
                        .extend(wired.iter().map(|hook| format!("WIRED {file} {hook}")));
                    if !missing.is_empty() {
                        self.wait(format!("MANUAL {file}: the project's hook manager config is edited by hand (after approval). Add:\n{snippet}"))
                    }
                }
                Action::Skip(why) => self.lines.push(format!("SKIP {why}")),
            }
        }
        Ok(())
    }
}

pub fn run(cfg: &Value, a: &Args) -> Output {
    let split = |list: &'static str| {
        a.get(list)
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
    };
    let guards = if a.has("guards") {
        split("guards")
    } else {
        config::strings(cfg, "/guards/gitHooks")
    };
    let unknown: Vec<_> = guards
        .iter()
        .copied()
        .filter(|h| !GIT_HOOKS.contains(h))
        .collect();
    if !unknown.is_empty() {
        return Err(format!(
            "unknown git hook(s): {} (known: {})",
            unknown.join(", "),
            GIT_HOOKS.join(", ")
        ));
    }
    let plan = plan(cfg, &guards, &split("agent-hooks"))?;
    if !guards.is_empty() && plan.manager.name == "git" {
        git(&["rev-parse", "--git-dir"])
            .map_err(|_| "not a git repository: nothing would run the hooks")?;
    }
    let mut apply = Apply {
        write: a.has("write"),
        merge: a.has("merge"),
        upgrade: a.has("upgrade"),
        written: 0,
        pending: 0,
        lines: vec![],
    };
    apply.run(&plan)?;
    let Apply {
        write,
        written,
        pending,
        mut lines,
        ..
    } = apply;
    let hooks = &plan.hooks;
    let old: Vec<_> = ["git", "claude"]
        .iter()
        .flat_map(|dir| {
            fs::read_dir(format!("{hooks}/{dir}"))
                .into_iter()
                .flatten()
                .flatten()
                .map(move |e| (dir, e))
        })
        .filter(|(_, e)| e.path().extension().is_some_and(|x| x == "mjs"))
        .map(|(dir, e)| format!("{hooks}/{dir}/{}", e.file_name().to_string_lossy()))
        .collect();
    if !old.is_empty() {
        lines.push(format!(
            "NOTE old Node.js hooks, not used by dt; delete them once nothing runs them: {}",
            old.join(", ")
        ))
    }
    let wires = |a: &Action| matches!(a, Action::Wire { status, .. } if *status != Status::Done);
    if plan.manager.name == "git" && plan.actions.iter().any(wires) {
        lines.push(format!("NOTE {} is not committed: every clone runs install-hooks again (or adopt a hook manager)", plan.manager.at))
    }
    let lock = fs::read_to_string(format!("{hooks}/dt.lock")).ok();
    if let Some(pin) = lock.filter(|_| write).map(|t| Pin::parse(&t)) {
        pin.seed()?;
        if let Some(why) = pin.runtime_problem() {
            lines.push(format!("NOTE {why}: run sh \"{hooks}/dt.sh\" setup"))
        }
        lines.push(format!(
            "NOTE commit {hooks}; each other machine runs once: sh \"{hooks}/dt.sh\" setup"
        ));
        if pin.sums.len() == 1 {
            lines.push(format!("NOTE this is a local build: dt.lock pins only {}; install a release to pin every platform", crate::pin::target()))
        }
    }
    lines.push(if !write {
        "PLAN only: nothing written. Rerun with --write after the user approves.".into()
    } else if pending > 0 {
        format!("HOOKS PARTIAL ({written} written, {pending} need a decision)")
    } else {
        format!("HOOKS DONE ({written} written)")
    });
    Ok((0, lines.join("\n")))
}

/// For `onboard --verify`: (passed, text) per hook.
pub fn verify(cfg: &Value) -> Result<Vec<(bool, String)>, String> {
    let guards = config::strings(cfg, "/guards/gitHooks");
    let plan = plan(cfg, &guards, &[])?;
    let hooks = &plan.hooks;
    let mut out = vec![];
    let mut ready = !guards.is_empty();
    for action in &plan.actions {
        match action {
            Action::Copy {
                file,
                status: Status::New,
                ..
            } => {
                ready = false;
                out.push((
                    false,
                    format!("hook file {file} missing (install-hooks --write)"),
                ))
            }
            Action::Wire {
                file, status, line, ..
            } => out.push(if *status == Status::Done {
                (true, format!("hook {file}"))
            } else {
                (false, format!("hook {file} does not run: {line}"))
            }),
            Action::Manual {
                file,
                missing,
                wired,
                ..
            } => {
                out.extend(wired.iter().map(|h| (true, format!("hook {h} in {file}"))));
                out.extend(
                    missing
                        .iter()
                        .map(|h| (false, format!("hook {h} not wired in {file}"))),
                );
            }
            _ => {}
        }
    }
    if ready {
        let pin =
            Pin::parse(&fs::read_to_string(format!("{hooks}/dt.lock")).map_err(|e| e.to_string())?);
        out.push(match pin.runtime_problem() {
            None => (true, format!("hook runtime dt {}", pin.version)),
            Some(why) => (false, format!("{why}: run sh \"{hooks}/dt.sh\" setup")),
        })
    }
    Ok(out)
}
/// For `onboard --scan`: the commands of the project's Claude Code hooks.
pub fn claude_hooks() -> Vec<String> {
    let settings = read_json(Path::new(SETTINGS))
        .ok()
        .flatten()
        .unwrap_or(Value::Null);
    let mut out = vec![];
    for (event, groups) in settings["hooks"].as_object().into_iter().flatten() {
        for group in items(groups) {
            let matcher = group["matcher"]
                .as_str()
                .map_or(String::new(), |m| format!("({m})"));
            out.extend(
                items(&group["hooks"])
                    .iter()
                    .map(|h| format!("{event}{matcher}: {}", text(&h["command"]))),
            )
        }
    }
    out
}
