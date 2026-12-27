mod agent;
mod capabilities;
mod config;
mod context;
mod decision;
mod design;
mod docs;
mod evidence;
mod fingerprint;
mod gate;
mod hooks;
mod http;
mod imports;
mod install;
mod install_hooks;
mod metrics;
mod onboard;
mod pin;
mod project;
mod publication;
mod report;
mod scope;
mod shell;
mod ship;
mod staged;
mod start;
mod state;
mod trace;
mod update;
mod verification;
mod workflow;
use project::Ticket;
use serde_json::Value;
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
};
/// Exit code and text for stdout. An error is wrong usage or unreadable input: exit 2, text on stderr.
type Output = Result<(u8, String), String>;

/// Name, arguments, and every option. Arguments that start with `--key` make the key required.
const COMMANDS: &[(&str, &str, &[&str])] = &[
    ("companion", "[--name <skill>] [--agent claude|codex|copilot]", &["name", "agent"]),
    ("start-run", "--key <KEY> [--agent claude|codex|copilot]", &["key", "agent"]),
    ("check-state", "--key <KEY> [--expect-phase <phase>]", &["key", "expect-phase"]),
    ("set-state", r#"--key <KEY> (--set <field.path>=<value> | --push <field.path>=<value>)... [--restore-gate g1|g2=<YYYY-MM-DD> --evidence "<source>"]"#, &["key", "set", "push", "restore-gate", "evidence"]),
    ("publication", "--key <KEY> [--snapshot <file> [--decision hold|resume]]", &["key","snapshot","decision"]),
    ("transition-state", "--key <KEY> --to <phase> --next <action> --reason <reason> [--gate g1|g2] [--resolve-blocker <AC>] [--repair <slice>]... [--set <field.path>=<value> | --push <field.path>=<value>]...", &["key", "to", "next", "reason", "gate", "resolve-blocker","repair", "set", "push"]),
    ("check-source-fingerprint", "--key <KEY> (--update | --check)", &["key", "check", "update"]),
    ("spec-decision", r#"--key <KEY> (--q <Qn> --decision <text> --source <text> | --add "<row>")"#, &["key", "q", "decision", "source", "add"]),
    ("check-test-design", "--key <KEY>", &["key"]),
    ("check-scope", "--key <KEY> [--since <ref>]", &["key", "since"]),
    ("metrics", "--key <KEY> | --last <N>", &["key","last"]),
    ("verification-plan", "--key <KEY> [--specs a,b]", &["key","specs"]),
    ("check-verification", "--key <KEY>", &["key"]),
    ("slice-gate", "--key <KEY> --label <slice|final|verify|review-rN> [--files a,b] [--specs a,b] [--trace | --trace-no-real] [--handoff <text for the next slice>]", &["key", "label", "files", "specs", "trace", "trace-no-real", "handoff"]),
    ("check-ac-trace", "--key <KEY> [--since <ref>] [--no-real]", &["key", "since", "no-real"]),
    ("collect-evidence", "--key <KEY> [--results <playwright, vitest or jest json>]... [--kind e2e|real]", &["key", "results", "kind"]),
    ("check-report", "--key <KEY>", &["key"]),
    ("check-staged", "--key <KEY> [--fix]", &["key", "fix"]),
    ("check-ship", "--key <KEY> [--branch-only | --before-push]", &["key", "branch-only", "before-push"]),
    ("test-titles", "--base <ref>", &["base"]),
    ("check-contract", "--key <KEY> [--source <file|url>] [--pattern <regex>] [--accept]", &["key", "source", "pattern", "accept"]),
    ("save-snapshot", "--key <KEY> --name <name> --from <file> [--kind k] [--version v] [--url u] [--check]", &["key", "name", "from", "kind", "version", "url", "check"]),
    ("check-schedule", "--key <KEY>", &["key"]),
    ("api", r#"get <path> | req <METHOD> <path> [json] --key <KEY> --approved "<label>" [--role r] [--fields a,b] [--max n]"#, &["key", "approved", "role", "fields", "max"]),
    ("check-boundaries", "[--since <ref>] [<file> ...]", &["since"]),
    ("check-i18n-keys", "[--since <ref>]", &["since"]),
    ("related-tests", "[--run] [--exclude <pattern>] <file> ...", &["run", "exclude"]),
    ("scoped-typecheck", "[--since <ref>] [--command <cmd>] [<file> ...]", &["since", "command"]),
    ("sample-px", "<png> <x,y,w,h> [...] [--ink #rrggbb]", &["ink"]),
    ("match-icon", "<design.svg> [--dir <folder>] [--top 5]", &["dir", "top"]),
    ("onboard", "--scan | --write-blocks [--create] | --verify", &["scan", "write-blocks", "create", "verify"]),
    ("install-hooks", "[--guards commit-msg,pre-commit,pre-push] [--agent-hooks claude] [--write] [--merge] [--upgrade]", &["guards", "agent-hooks", "write", "merge", "upgrade"]),
    ("install", "[--check | --apply] [--companions] [--npx] [--project [--dir <root>]] [--since <version>]", &["check", "apply", "companions", "npx", "project", "dir", "since"]),
    ("update", "[--check] [--project [--dir <root>]]", &["check", "project", "dir"]),
];
/// Options without a value.
const FLAGS: &[&str] = &[
    "update",
    "check",
    "branch-only",
    "before-push",
    "trace",
    "trace-no-real",
    "no-real",
    "fix",
    "accept",
    "run",
    "scan",
    "write-blocks",
    "create",
    "verify",
    "write",
    "merge",
    "upgrade",
    "apply",
    "companions",
    "npx",
    "project",
];
/// Commands that take arguments without a name.
const WITH_WORDS: &[&str] = &[
    "api",
    "check-boundaries",
    "related-tests",
    "scoped-typecheck",
    "sample-px",
    "match-icon",
];

#[derive(Default)]
struct Args {
    options: HashMap<String, Vec<String>>,
    words: Vec<String>,
}
impl Args {
    fn get(&self, k: &str) -> &str {
        self.all(k).last().map_or("", String::as_str)
    }
    fn has(&self, k: &str) -> bool {
        self.options.contains_key(k)
    }
    fn all(&self, k: &str) -> impl Iterator<Item = &String> {
        self.options.get(k).into_iter().flatten()
    }
    fn parse(
        mut args: impl Iterator<Item = String>,
        allowed: &[&str],
        words: bool,
    ) -> Result<Self, String> {
        let mut opts = Self::default();
        while let Some(arg) = args.next() {
            if words && !arg.starts_with("--") {
                opts.words.push(arg);
                continue;
            }
            let k = arg
                .strip_prefix("--")
                .filter(|k| allowed.contains(k))
                .ok_or_else(|| format!("Unknown argument: {arg}"))?;
            let value = if FLAGS.contains(&k) {
                "true".into()
            } else {
                args.next()
                    .filter(|s| !s.starts_with("--"))
                    .ok_or_else(|| format!("{arg} needs a value"))?
            };
            opts.options.entry(k.into()).or_default().push(value);
        }
        Ok(opts)
    }
}

fn skill_root() -> Result<PathBuf, String> {
    if let Some(root) = env::var_os("DT_SKILL_ROOT") {
        return Ok(root.into());
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    exe.ancestors()
        .find(|p| p.join("SKILL.md").is_file() && p.join("reference/companion-skills.md").is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            "Cannot find delivering-tickets. Set DT_SKILL_ROOT to the skill directory.".into()
        })
}
fn read_line(root: &Path, file: &str) -> String {
    format!(
        "READ {}",
        root.join(file).display().to_string().replace('\\', "/")
    )
}
fn help() -> String {
    let mut lines = vec!["Usage: dt <command> [options]".to_string(), String::new()];
    lines.extend(
        COMMANDS
            .iter()
            .map(|(name, args, _)| format!("  {name} {args}")),
    );
    lines.push(format!("  {}", hooks::USAGE.replace("Usage: ", "")));
    lines.join("\n")
}

fn incomplete(command: &str, arguments: &str, a: &Args) -> bool {
    let incomplete = match command {
        "spec-decision" => {
            a.get("add").is_empty()
                && (a.get("q").is_empty() || a.get("source").is_empty() || !a.has("decision"))
        }
        "publication" => a.has("decision") && !a.has("snapshot"),
        "set-state" => !["set", "push", "restore-gate"].iter().any(|k| a.has(k)),
        "transition-state" => {
            ["to", "next", "reason"].iter().any(|k| a.get(k).is_empty())
                || !matches!(a.get("gate"), "" | "g1" | "g2")
        }
        "check-source-fingerprint" => a.has("update") == a.has("check"),
        "slice-gate" => a.get("label").is_empty(),
        "test-titles" => a.get("base").is_empty(),
        "save-snapshot" => a.get("name").is_empty() || a.get("from").is_empty(),
        _ => false,
    };
    incomplete || arguments.starts_with("--key") && a.get("key").is_empty() && command != "metrics"
}

pub fn run(mut args: impl Iterator<Item = String>) -> Output {
    let command = args.next().unwrap_or_default();
    match command.as_str() {
        "--version" | "-V" => return Ok((0, format!("dt {}", env!("CARGO_PKG_VERSION")))),
        "--help" | "-h" => return Ok((0, help())),
        "hook" => return hooks::run(&args.collect::<Vec<_>>()),
        _ => {}
    }
    let (_, arguments, options) = COMMANDS
        .iter()
        .find(|(name, ..)| *name == command)
        .ok_or_else(help)?;
    let usage = format!("Usage: {command} {arguments}");
    let mut args = args.peekable();
    if matches!(args.peek().map(String::as_str), Some("--help" | "-h")) {
        return Ok((0, usage.replace("Usage: ", "Usage: dt ")));
    }
    let a = Args::parse(args, options, WITH_WORDS.contains(&command.as_str()))?;
    let key = a.get("key");
    if incomplete(&command, arguments, &a) {
        return Err(usage);
    }
    if matches!(key, "." | "..") || key.contains(['/', '\\', ':']) {
        return Err("Expected a ticket key, not a path".into());
    }
    if command == "sample-px" {
        return capabilities::sample::run(&a, &usage);
    }
    if command == "install" {
        return install::run(&a);
    }
    if command == "update" {
        return update::run(&a);
    }
    let config = config::load()?;
    if command == "onboard" {
        return onboard::run(config, &a, &usage);
    }
    if command == "companion" {
        return agent::resolve(
            &skill_root()?,
            &config.unwrap_or(Value::Null),
            &agent::selected(&a)?,
            a.get("name"),
        );
    }
    if command == "start-run" {
        return start::run(key, &a, config);
    }
    if config.is_none()
        && matches!(
            command.as_str(),
            "check-boundaries" | "check-i18n-keys" | "related-tests" | "scoped-typecheck"
        )
    {
        return Err("No delivery.config.json in this folder".into());
    }
    let config = config.unwrap_or(Value::Null);
    match command.as_str() {
        "metrics" => return metrics::run(&config, &a),
        "test-titles" => return staged::titles(&config, a.get("base")),
        "install-hooks" => return install_hooks::run(&config, &a),
        "check-test-design" => return design::run(&config, key),
        "collect-evidence" => return evidence::run(&config, key, &a),
        "spec-decision" => return decision::run(&config, key, &a),
        "check-contract" => return capabilities::contract::run(&config, key, &a),
        "save-snapshot" => return capabilities::snapshot::run(&config, key, &a),
        "check-schedule" => return capabilities::schedule::run(&config, key),
        "api" => return capabilities::api::run(&config, &a, &usage),
        "check-boundaries" => return capabilities::boundaries::run(&config, &a),
        "check-i18n-keys" => return capabilities::i18n::run(&config, &a),
        "related-tests" => return capabilities::related::run(&config, &a, &usage),
        "scoped-typecheck" => return capabilities::typecheck::run(&config, &a),
        "match-icon" => return capabilities::icons::run(&config, &a, &usage),
        _ => {}
    }
    let real_api = config["capabilities"]["real-api"]["enabled"] == true;
    let mut ticket = Ticket::load(key, &config)?;
    let state = &ticket.data;
    match command.as_str() {
        "check-ship" => {
            if a.has("before-push") {
                if a.has("branch-only")
                    || !matches!(state::word(&state["phase"]), "publish" | "done")
                {
                    return Err("before-push requires full checks in publish or legacy done".into());
                }
                match state::delivery_target(state)? {
                    "push" | "pr" => (),
                    target => return Err(format!("deliveryTarget {target} excludes push")),
                }
            }
            return ship::run(&config, state, key, a.has("branch-only"));
        }
        "check-scope" => return scope::run(&config, state, key, a.get("since")),
        "check-staged" => return staged::run(&config, state, key, a.has("fix")),
        "check-report" => return report::run(&config, state, key),
        "check-ac-trace" => {
            return trace::run(&config, state, key, a.get("since"), a.has("no-real"))
        }
        "verification-plan" => return gate::plan(&config, state, key, &a),
        "check-verification" => return verification::check(&config, state, key),
        "slice-gate" => {
            if a.has("handoff") {
                workflow::known_slice(state, a.get("label"), a.get("handoff"))?;
            }
            let (code, mut out) = gate::run(&config, state, key, &a)?;
            if code == 0 && a.has("handoff") {
                // The checks can take minutes; another writer may have saved in between.
                let mut ticket = Ticket::load(key, &config)?;
                out.push_str(&workflow::finish_slice(&mut ticket, &a, key)?);
            }
            return Ok((code, out));
        }
        _ => {}
    }
    let mut checked = vec![];
    if command == "transition-state" {
        match leaving(&config, state, key, a.get("to"), real_api)? {
            Ok(names) => checked = names,
            Err(refused) => return Ok(refused),
        }
    }
    if state.is_null() {
        return Err(if command == "check-source-fingerprint" {
            format!("Missing state for {key}")
        } else {
            format!("Missing {}", ticket.file.display())
        });
    }
    match command.as_str() {
        "check-state" => check_state(&config, state, a.get("expect-phase"), real_api),
        "publication" => publication::run(&config, state, key, &a),
        "set-state" => workflow::set(&mut ticket, &a, &config, real_api),
        "transition-state" => {
            let (code, mut out) = workflow::transition(&mut ticket, &a, &config, real_api)?;
            if code == 0 {
                if !checked.is_empty() {
                    out.push_str(&format!("\nCHECKS OK ({})", checked.join(", ")));
                }
                if workflow::clear_point(&ticket.data) {
                    out.extend(context::clear_line(key).map(|line| format!("\n{line}")));
                }
            }
            Ok((code, out))
        }
        "check-source-fingerprint" => fingerprint::run(&ticket, a.has("update")),
        _ => unreachable!("{command} is in COMMANDS but not dispatched"),
    }
}
/// The checks a phase must have passed, run when it is left: their names, or what is red.
fn leaving(
    cfg: &Value,
    s: &Value,
    key: &str,
    to: &str,
    real_api: bool,
) -> Result<Result<Vec<&'static str>, (u8, String)>, String> {
    let sliced = !state::items(&s["slices"]).is_empty();
    let from = s["phase"].as_str().unwrap_or_default();
    let names: &[&str] = match (from, to) {
        ("plan", "g1") if sliced => &["check-state", "check-test-design", "check-ac-trace"],
        ("verify", "review") if sliced => &[
            "check-verification",
            "check-state",
            "check-test-design",
            "check-ac-trace",
            "check-scope",
        ],
        ("review", "g2") if sliced => &[
            "check-verification",
            "check-state",
            "check-test-design",
            "check-ac-trace",
            "check-scope",
            "check-report",
        ],
        // Code ships only with its two-axis review reported in section 4.
        ("g2", "ship") if sliced => &["check-verification", "check-ac-trace", "check-report"],
        ("ship", "publish") if sliced => &["check-verification"],
        ("verify", "review") | ("review", "g2") | ("g2", "ship") | ("ship", "publish")
            if verification::path(cfg, key).exists() =>
        {
            &["check-verification"]
        }
        _ => &[],
    };
    let mut failed = vec![];
    let mut worst = 0;
    for name in names {
        let result = match *name {
            "check-state" => check_state(cfg, s, "", real_api),
            "check-test-design" => design::run(cfg, key),
            "check-ac-trace" => trace::run(cfg, s, key, "", false),
            "check-scope" => scope::run(cfg, s, key, ""),
            "check-report" => report::run(cfg, s, key),
            _ => verification::check(cfg, s, key),
        };
        let (code, out) = result.unwrap_or_else(|error| (2, error));
        if code != 0 {
            let red = out.lines().filter(|l| !l.starts_with("WARN"));
            // why: the tests of the plan are written after G1.
            let unwritten = |l: &str| {
                to == "g1"
                    && (l.ends_with(" does not exist")
                        || l.ends_with(" not found in the ticket's E2E files"))
            };
            let red: Vec<_> = red.filter(|l| !unwritten(l)).collect();
            if to == "g1" && code == 1 && !red.iter().any(|l| l.starts_with("FAIL")) {
                continue;
            }
            worst = worst.max(code);
            failed.push(format!("{name}:"));
            failed.extend(red.iter().map(|l| format!("  {l}")));
        }
    }
    if failed.is_empty() {
        return Ok(Ok(names.to_vec()));
    }
    failed.push(format!("TRANSITION RED: {from} stays open"));
    Ok(Err((worst, failed.join("\n"))))
}
fn check_state(cfg: &Value, s: &Value, expected: &str, real_api: bool) -> Output {
    let mut problems = state::problems(s, expected, real_api);
    problems.extend(state::retro_file(s, cfg));
    if problems.is_empty() {
        Ok((0, format!("STATE OK ({})", state::text(&s["phase"]))))
    } else {
        Ok(red("state", problems, "STATE RED"))
    }
}
fn red(kind: &str, problems: Vec<String>, last: &str) -> (u8, String) {
    let mut lines: Vec<_> = problems
        .iter()
        .map(|p| format!("FAIL {kind}: {p}"))
        .collect();
    lines.push(last.to_string());
    (1, lines.join("\n"))
}
fn read_json(path: &Path) -> Result<Option<Value>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| format!("Invalid JSON in {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Cannot read {}: {e}", path.display())),
    }
}

#[cfg(test)]
mod instruction_tests {
    use super::*;

    #[test]
    fn documented_commands_include_required_options() {
        fn collect(path: PathBuf, files: &mut Vec<PathBuf>) {
            if path.is_dir() {
                for entry in std::fs::read_dir(path).unwrap() {
                    collect(entry.unwrap().path(), files);
                }
            } else if path.extension().is_some_and(|ext| ext == "md") {
                files.push(path);
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let mut files = vec![];
        for dir in ["SKILL.md", "phases", "reference", "capabilities"] {
            collect(root.join(dir), &mut files);
        }
        let mut failures = vec![];
        for path in files {
            for (i, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
                for example in line.split("<dt> ").skip(1) {
                    let example = example.split('`').next().unwrap();
                    let mut tokens = example.split_whitespace();
                    let Some(command) = tokens.next() else {
                        continue;
                    };
                    let Some((_, usage, allowed)) =
                        COMMANDS.iter().find(|(name, ..)| *name == command)
                    else {
                        continue;
                    };
                    // Markdown examples contain quoted prose and placeholders. Check the option names only.
                    let mut args = Args::default();
                    for option in tokens.filter_map(|t| t.strip_prefix("--")) {
                        if allowed.contains(&option) {
                            args.options.insert(
                                option.into(),
                                vec![if option == "gate" { "g1" } else { "value" }.into()],
                            );
                        }
                    }
                    if incomplete(command, usage, &args) {
                        failures.push(format!("{}:{} {example}", path.display(), i + 1));
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Missing required options:\n{}",
            failures.join("\n")
        );
    }
}
