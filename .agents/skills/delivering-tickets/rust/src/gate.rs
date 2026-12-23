use crate::{
    config, docs, scope,
    shell::{self, quote},
    state::items,
    verification, Args, Output, Value,
};
use regex::Regex;
use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    time::{Duration, Instant},
};

/// A comma-separated list of paths, written the way git writes them, so `./e2e\a.spec.ts` equals `e2e/a.spec.ts`.
fn split(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|f| f.trim().replace('\\', "/"))
        .map(|f| f.trim_start_matches("./").to_string())
        .filter(|f| !f.is_empty())
        .collect()
}
/// The test files next to the given files, and the given files that are tests themselves.
pub fn tests(cfg: &Value, files: &[String]) -> Result<Vec<String>, String> {
    let pattern = scope::test_pattern(cfg)?;
    let mut selected = BTreeSet::new();
    for f in files {
        if pattern.find(f).is_some() {
            selected.insert(f.clone());
            continue;
        }
        let (dir, name) = f
            .rsplit_once('/')
            .map_or((String::new(), f.as_str()), |(d, n)| (format!("{d}/"), n));
        let (stem, ext) = name
            .rsplit_once('.')
            .map_or((name, String::new()), |(s, e)| (s, format!(".{e}")));
        let mut candidates = vec![
            format!("{dir}{stem}.test{ext}"),
            format!("{dir}{stem}.spec{ext}"),
            format!("{dir}__tests__/{stem}.test{ext}"),
            format!("{dir}__tests__/{stem}{ext}"),
            format!("{dir}test_{stem}{ext}"),
            format!("{dir}{stem}_test{ext}"),
        ];
        if ext == ".py" {
            candidates.push(format!("tests/test_{stem}.py"))
        }
        selected.extend(candidates.into_iter().filter(|f| Path::new(f).exists()));
    }
    Ok(selected.into_iter().collect())
}

/// Test files named for the check that git has never seen: a wrong path, not a deleted test.
fn unknown_tests(cfg: &Value, files: &[String]) -> Result<Vec<String>, String> {
    let pattern = scope::test_pattern(cfg)?;
    let mut unknown = vec![];
    for f in files {
        if pattern.find(f).is_none() || Path::new(f).exists() {
            continue;
        }
        let history = scope::git(&["--literal-pathspecs", "log", "-1", "--format=%H", "--", f]);
        if history.unwrap_or_default().trim().is_empty() {
            unknown.push(f.clone())
        }
    }
    Ok(unknown)
}

enum Step {
    Trace(bool),
    Run(String, String),
    Skip(&'static str, String),
    Fail(&'static str, String),
    Scope,
    Missing(String, String),
}
impl Step {
    fn name(&self) -> &str {
        match self {
            Self::Scope => "scope",
            Self::Trace(_) => "ac-trace",
            Self::Run(n, _) | Self::Missing(n, _) => n,
            Self::Skip(n, _) | Self::Fail(n, _) => n,
        }
    }
}
pub fn plan(cfg: &Value, s: &Value, key: &str, a: &Args) -> Output {
    let mut opts = Args::default();
    opts.options.insert("label".into(), vec!["verify".into()]);
    opts.options
        .insert("specs".into(), vec![a.get("specs").into()]);
    let mut lines = vec![];
    for step in steps(cfg, s, key, &opts)?.checks {
        lines.push(match &step {
            Step::Skip("tests", why) => format!("N/A tests — {why}"),
            Step::Skip(n, why) => format!("SKIP {n} — {why}"),
            Step::Missing(n, why) => format!("NOT_RUN {n} — {why}"),
            Step::Fail(n, why) => format!("FAIL {n} — {why}"),
            _ => format!("RUN {}", step.name()),
        })
    }
    Ok((0, lines.join("\n")))
}
/// The option that leaves out the tests the user accepted red, or nothing. `name`: the command that holds it.
/// `{pattern}` is a regular expression of the ids (Jest, Vitest, Go, Playwright), `{patternOr}` the ids joined with
/// ` or ` (`pytest -k`), `{patternGo}` the regular expression with `_` for spaces (Go subtest names).
pub fn exclude(cfg: &Value, name: &str, ids: &[&str]) -> Result<String, String> {
    let Some(option) = config::command(cfg, name).filter(|_| !ids.is_empty()) else {
        return Ok(String::new());
    };
    // why: the ids end up inside the project's command line, and `|` separates them in the pattern.
    if let Some(id) = ids
        .iter()
        .find(|id| id.contains(['"', '`', '$', '%', '!', '\\', '|', '\n', '\r']))
    {
        return Err(format!(
            "acceptedRedTests: cannot safely pass {id:?} to {name}; use a part of the title without quotes, $, %, !, | or \\"
        ));
    }
    let word = Regex::new("^[A-Za-z0-9_-]+$").unwrap();
    if option.contains("{patternOr}") {
        if let Some(id) = ids.iter().find(|id| !word.is_match(id)) {
            return Err(format!(
                "acceptedRedTests: {id:?} cannot go into a pytest -k expression ({name}); use the test's name: letters, digits, _ and -"
            ));
        }
    }
    let special = Regex::new(r"[.^*+?()\[\]{}]").unwrap();
    let pattern: Vec<_> = ids
        .iter()
        .map(|id| special.replace_all(id, "\\$0"))
        .collect();
    Ok(format!(
        " {}",
        shell::fill(option, &[])?
            .replace("{patternOr}", &ids.join(" or "))
            .replace("{patternGo}", &pattern.join("|").replace(' ', "_"))
            .replace("{pattern}", &pattern.join("|"))
    ))
}
/// The command with the exclusion option where the project wrote `{exclude}`, or at its end: an option after
/// `{files} | tee log` would go to `tee`.
pub fn with_exclude(command: &str, suffix: &str) -> String {
    if command.contains("{exclude}") {
        command.replace("{exclude}", suffix.trim_start())
    } else {
        format!("{command}{suffix}")
    }
}
/// Changed specs left out of `--specs`, sorted by the plan.
#[derive(Default)]
struct Missed {
    /// A test id from the plan's E2E or Visual column is in them.
    planned: Vec<String>,
    /// No planned id is in them. A spec with only real-API ids is in neither list: test-real runs it.
    unplanned: Vec<String>,
    /// Why the plan could not be read; then every missed spec is in `unplanned`.
    unread: Option<String>,
}
fn missed_specs(
    cfg: &Value,
    key: &str,
    files: &[String],
    specs: &[String],
) -> Result<Missed, String> {
    let pattern = scope::test_pattern(cfg)?;
    let (rows, unread) = match docs::Documents::load(cfg, key) {
        Ok(d) => (d.tests(), None),
        Err(e) => (vec![], Some(e)),
    };
    let ids = |columns: &[&str]| -> Result<Vec<String>, String> {
        let cells: Vec<&str> = rows
            .iter()
            .flat_map(|r| columns.iter().map(|c| r.get(c)))
            .collect();
        docs::expand(&cells.join(" "), false)
    };
    let (shown, real) = (ids(&["e2e", "visual"])?, ids(&["real"])?);
    let has = |text: &str, id: &String| docs::has_id(text, id);
    let (mut planned, mut unplanned) = (vec![], vec![]);
    for f in files {
        if !config::starts_with_any(cfg, "/e2ePaths", f)
            || pattern.find(f).is_none()
            || specs.contains(f)
        {
            continue;
        }
        let text = fs::read_to_string(f).unwrap_or_default();
        if shown.iter().any(|id| has(&text, id)) {
            planned.push(f.clone())
        } else if !real.iter().any(|id| has(&text, id)) {
            unplanned.push(f.clone())
        }
    }
    Ok(Missed {
        planned,
        unplanned,
        unread,
    })
}
struct GatePlan {
    changed: Vec<String>,
    checks: Vec<Step>,
}

fn steps(cfg: &Value, s: &Value, key: &str, a: &Args) -> Result<GatePlan, String> {
    if !key
        .chars()
        .all(|c| c.is_alphanumeric() || "-_.#".contains(c))
    {
        return Err("Invalid ticket key for project commands".into());
    }
    // why: a retro changes the project outside any ticket's plan; the ticket's commits and scope are not its own.
    let retro = a.get("label") == "retro";
    let mut files = if !a.get("files").is_empty() {
        split(a.get("files"))
    } else if retro {
        scope::changed("")?
    } else {
        verification::files(cfg, s, key)?
    };
    let dirs = scope::directories(cfg, key);
    let changed = files.clone();
    let specs = split(a.get("specs"));
    shell::check_names(files.iter().chain(&specs))?;
    let unknown = unknown_tests(cfg, &files)?;
    let docs = Regex::new(r"(?i)\.(md|txt|png|jpe?g|gif|webm|mp4|zip)$").unwrap();
    files.retain(|f| {
        !dirs.iter().any(|p| f.starts_with(p)) && !docs.is_match(f) && Path::new(f).exists()
    });
    let caps = &cfg["capabilities"];
    let review = Regex::new(r"^(verify|review-r[0-9]+)$").unwrap();
    let missed = if review.is_match(a.get("label")) {
        missed_specs(cfg, key, &files, &specs)?
    } else {
        Default::default()
    };
    let accepted: Vec<_> = items(&s["acceptedRedTests"])
        .iter()
        .filter_map(|i| i["id"].as_str())
        .collect();
    let wide = Regex::new(r"^(final|verify|review-r[0-9]+|retro)$")
        .unwrap()
        .is_match(a.get("label"));
    let cmd = |k: &str| cfg["commands"][k].as_str().unwrap_or("");
    let tool = |name: &str| {
        if caps[name]["enabled"] == true {
            caps[name]["tool"].as_str().unwrap_or("")
        } else {
            ""
        }
    };
    let fill = |v: &str| shell::fill(v, &files);
    let mut result = Vec::new();
    let add = |list: &mut Vec<Step>, n: &str, c: String| {
        if !c.is_empty() {
            list.push(Step::Run(n.into(), c))
        }
    };
    let source =
        Regex::new(r"(?i)\.([cm]?[jt]sx?|go|rs|py|java|kt|swift|cs|rb|php|cpp|vue|svelte)$")
            .unwrap();
    // why: a linter given only data or doc files (a slice of `.json` and `.md`) fails with "no files to lint".
    let sources: Vec<String> = files
        .iter()
        .filter(|f| source.is_match(f))
        .cloned()
        .collect();
    if !files.is_empty() && !cmd("lintFiles").is_empty() {
        if !sources.is_empty() {
            add(
                &mut result,
                "lint",
                shell::fill(cmd("lintFiles"), &sources)?,
            )
        } else if wide {
            add(&mut result, "lint", fill(cmd("lint"))?)
        } else {
            result.push(Step::Skip(
                "lint",
                "no source file to lint among these files".into(),
            ))
        }
    } else {
        add(&mut result, "lint", fill(cmd("lint"))?)
    }
    if wide || cfg["gate"]["typecheckOnSlice"] == true {
        let scoped = tool("scoped-typecheck");
        add(
            &mut result,
            "typecheck",
            if scoped.is_empty() {
                fill(cmd("typecheck"))?
            } else {
                fill(scoped)?
            },
        );
    }
    let related = tool("related-tests");
    let exclude_suffix = exclude(cfg, "testExclude", &accepted)?;
    // Planned E2E tests have a TC id; any other accepted test is a unit or component test.
    if exclude_suffix.is_empty() && accepted.iter().any(|id| !id.starts_with("TC-")) {
        result.push(Step::Skip(
            "accepted red tests",
            "commands.testExclude is not configured".into(),
        ))
    }
    // why: a test the ticket names must run; skipping it would let the gate go green without it.
    if !unknown.is_empty() {
        result.push(Step::Fail(
            "tests",
            format!("test files not found: {}", unknown.join(", ")),
        ))
    }
    if !files.is_empty() && !related.is_empty() {
        // The skill's own selector runs commands.testFiles itself: it gets the ids, checked above.
        let runs_own_selector = Regex::new(r#"^\s*"?(\{dt\}|dt(\.exe)?)"?\s+related-tests(\s|$)"#)
            .unwrap()
            .is_match(related);
        let suffix = if runs_own_selector && !exclude_suffix.is_empty() {
            format!(" --exclude {}", quote(&[accepted.join("|")]))
        } else {
            exclude_suffix.clone()
        };
        add(&mut result, "tests", fill(&with_exclude(related, &suffix))?)
    } else {
        let selected = tests(cfg, &files)?;
        if selected.is_empty() {
            if wide
                && specs.is_empty()
                && changed.iter().any(|f| source.is_match(f))
                && unknown.is_empty()
            {
                result.push(Step::Missing(
                    "tests".into(),
                    "no tests selected for changed source files".into(),
                ))
            } else if unknown.is_empty() {
                result.push(Step::Skip(
                    "tests",
                    "no test selected for these files".into(),
                ))
            }
        } else if cmd("testFiles").is_empty() {
            let named: Vec<_> = selected
                .iter()
                .filter(|f| files.contains(f) && !specs.contains(f))
                .cloned()
                .collect();
            result.push(if named.is_empty() {
                Step::Missing(
                    "tests".into(),
                    "commands.testFiles is not configured".into(),
                )
            } else {
                Step::Fail(
                    "tests",
                    format!(
                        "commands.testFiles is not configured, so these cannot run: {}",
                        named.join(", ")
                    ),
                )
            })
        } else {
            add(
                &mut result,
                "tests",
                shell::fill(&with_exclude(cmd("testFiles"), &exclude_suffix), &selected)?,
            )
        }
    }
    // why: capability `e2e` is about browser evidence; an API suite has specs to run without it.
    if !specs.is_empty() && cmd("e2eSpecs").is_empty() {
        result.push(Step::Missing(
            "e2e".into(),
            "commands.e2eSpecs is not configured".into(),
        ))
    } else if !specs.is_empty() {
        let command = with_exclude(cmd("e2eSpecs"), &exclude(cfg, "e2eExclude", &accepted)?);
        add(
            &mut result,
            "e2e",
            fill(&command)?.replace("{specs}", &quote(&specs)),
        );
    }
    let Missed {
        planned,
        unplanned,
        unread,
    } = missed;
    if let Some(why) = unread.filter(|_| !unplanned.is_empty()) {
        result.push(Step::Fail(
            "e2e",
            format!(
                "cannot read the plan to sort the changed specs not given with --specs ({}): {why}",
                unplanned.join(", ")
            ),
        ))
    } else if !unplanned.is_empty() {
        result.push(Step::Skip(
            "e2e",
            format!(
                "changed specs not run, pass them with --specs: {}",
                unplanned.join(", ")
            ),
        ))
    }
    if !planned.is_empty() {
        result.push(Step::Fail(
            "e2e",
            format!(
                "changed specs the plan lists for E2E or Visual were not run, pass them with --specs: {}",
                planned.join(", ")
            ),
        ))
    }
    if let Some(caps) = caps.as_object() {
        for (n, cap) in caps {
            if cap["enabled"] == true {
                if let Some(c) = cap["check"].as_str() {
                    add(
                        &mut result,
                        &format!("cap:{n}"),
                        fill(c)?.replace("{key}", key),
                    )
                }
            }
        }
    }
    for script in items(&cfg["projectScripts"]) {
        if script["required"] == true
            && (script["phase"] == "always"
                || script["phase"] == if wide { "verify" } else { "code" })
        {
            let name = format!("script:{}", script["name"].as_str().unwrap_or(""));
            let command = script["command"].as_str().unwrap_or("");
            if script["destructive"] == true || command.trim().is_empty() {
                result.push(Step::Missing(
                    name,
                    "requires a safe configured command".into(),
                ));
            } else {
                add(&mut result, &name, fill(command)?);
            }
        }
    }
    if !retro {
        result.push(Step::Scope);
    }
    let no_real = !a.get("trace-no-real").is_empty();
    if a.get("label") == "verify" && a.get("files").is_empty() {
        result.push(Step::Trace(false));
    } else if no_real || !a.get("trace").is_empty() {
        result.push(Step::Trace(no_real));
    }
    if wide {
        let mut needed = BTreeSet::new();
        for rule in items(&cfg["gate"]["verification"]) {
            let pattern = Regex::new(
                rule["pattern"]
                    .as_str()
                    .ok_or("Missing verification pattern")?,
            )
            .map_err(|e| format!("gate.verification: {e}"))?;
            if changed.iter().any(|f| pattern.is_match(f)) {
                needed.insert(rule["check"].as_str().ok_or("Missing verification check")?);
            }
        }
        for name in needed {
            if let Some(i) = result
                .iter()
                .position(|step| step.name() == name && matches!(step, Step::Skip(..)))
            {
                result.remove(i);
            }
            if !result.iter().any(|step| step.name() == name) {
                // A matching rule turns an optional project script into a step of this run.
                let script = name.strip_prefix("script:").and_then(|n| {
                    items(&cfg["projectScripts"])
                        .iter()
                        .find(|s| s["name"].as_str() == Some(n))
                });
                let command = script
                    .filter(|s| s["destructive"] != true)
                    .and_then(|s| s["command"].as_str())
                    .filter(|c| !c.trim().is_empty());
                match (script, command) {
                    (_, Some(c)) => add(&mut result, name, fill(c)?),
                    (Some(_), None) => result.push(Step::Missing(
                        name.into(),
                        "requires a safe configured command".into(),
                    )),
                    (None, None) => result.push(Step::Missing(
                        name.into(),
                        "required by gate.verification".into(),
                    )),
                }
            }
        }
    }
    Ok(GatePlan {
        changed,
        checks: result,
    })
}

fn execute(command: &str, timeout: Duration) -> Result<(bool, String, Option<i32>), String> {
    let run = shell::capture(command, timeout, &[]).map_err(|e| e.to_string())?;
    let note = if run.timed_out {
        "\nCommand timed out"
    } else {
        ""
    };
    Ok((
        run.ok,
        format!("$ {command}\n{}{}{note}", run.stdout, run.stderr),
        run.exit_code,
    ))
}
fn excerpt(log: &str) -> Vec<String> {
    let re = Regex::new("(?i)error|fail|✖|✗|×|expected|received|assert|not ok|exception|traceback")
        .unwrap();
    let mut lines: Vec<_> = log.lines().filter(|l| re.is_match(l)).take(12).collect();
    if lines.is_empty() {
        lines = log
            .lines()
            .rev()
            .filter(|l| !l.is_empty())
            .take(12)
            .collect();
        lines.reverse();
    }
    lines
        .iter()
        .map(|l| l.chars().take(300).collect())
        .collect()
}
pub fn run(cfg: &Value, s: &Value, key: &str, a: &Args) -> Output {
    let label = match a.get("label") {
        "verify" if !a.get("files").is_empty() => "verify-partial",
        label => label,
    };
    if label.contains(['/', '\\', ':']) || matches!(label, "." | "..") {
        return Err("Invalid gate label".into());
    }
    let plan = steps(cfg, s, key, a)?;
    let timeout = Duration::from_millis(config::integer(cfg, "/gate/timeoutMs"));
    let raw = std::env::temp_dir()
        .join("delivering-tickets")
        .join(key.to_lowercase())
        .join(label);
    fs::create_dir_all(&raw).map_err(|e| e.to_string())?;
    let mut out = vec![];
    let mut rows = vec![
        format!("# Gate {label}"),
        String::new(),
        "| Step | Status | Time | Log / note |".into(),
        "| --- | --- | --- | --- |".into(),
    ];
    let mut details = vec![];
    let mut bad = false;
    let safe = Regex::new("[^a-zA-Z0-9-]+").unwrap();
    let full = label == "verify";
    let mut checks = vec![];
    let fingerprint = if full {
        let digest = verification::fingerprint(cfg, &plan.changed)?;
        fs::create_dir_all(verification::path(cfg, key).parent().unwrap())
            .map_err(|e| e.to_string())?;
        verification::save(
            cfg,
            key,
            &serde_json::json!({"fingerprint":digest,"checks":[]}),
        )?;
        digest
    } else {
        String::new()
    };
    for step in plan.checks {
        let mut exit_code = None;
        let started = Instant::now();
        let (name, status, seconds, note, log, errors) = match step {
            Step::Trace(no_real) => {
                let start = Instant::now();
                let (code, output) =
                    crate::trace::run(cfg, s, key, "", no_real).unwrap_or_else(|e| (2, e));
                exit_code = Some(i32::from(code));
                let log = format!(
                    "$ dt check-ac-trace --key {key}{}\n{output}\n",
                    if no_real { " --no-real" } else { "" }
                );
                let file = raw.join("ac-trace.log");
                fs::write(&file, &log).map_err(|e| e.to_string())?;
                (
                    "ac-trace".into(),
                    if code == 0 { "GREEN" } else { "RED" },
                    Some(format!("{:.1}", start.elapsed().as_secs_f64())),
                    String::new(),
                    Some(file.to_string_lossy().replace('\\', "/")),
                    if code == 0 { vec![] } else { excerpt(&log) },
                )
            }
            Step::Missing(name, why) => (name, "NOT_RUN", None, why, None, vec![]),
            Step::Skip(name, why) => (name.to_owned(), "SKIP", None, why, None, vec![]),
            Step::Fail(name, why) => (name.to_owned(), "RED", None, why, None, vec![]),
            Step::Scope => {
                let problems = scope::inspect(cfg, s, key, "")
                    .map(|r| r.problems)
                    .unwrap_or_else(|e| vec![e]);
                let (status, note) = if problems.is_empty() {
                    ("GREEN", "ok".into())
                } else {
                    ("RED", format!("{} problem(s)", problems.len()))
                };
                (
                    "scope".into(),
                    status,
                    Some("0".into()),
                    note,
                    None,
                    problems,
                )
            }
            Step::Run(name, cmd) => {
                let start = Instant::now();
                let (ok, log, code) = execute(&cmd, timeout)?;
                exit_code = code;
                // The bundled selector exits successfully on an empty selection.
                // Only its first output line describes whether a runner started.
                let empty = name == "tests" && log.lines().nth(1) == Some("RELATED TESTS 0");
                let f = raw.join(format!("{}.log", safe.replace_all(&name, "_")));
                fs::write(&f, &log).map_err(|e| e.to_string())?;
                (
                    name,
                    if empty {
                        "NOT_RUN"
                    } else if ok {
                        "GREEN"
                    } else {
                        "RED"
                    },
                    Some(format!("{:.1}", start.elapsed().as_secs_f64())),
                    if empty {
                        "no related tests selected".into()
                    } else {
                        String::new()
                    },
                    Some(f.to_string_lossy().replace('\\', "/")),
                    if ok { vec![] } else { excerpt(&log) },
                )
            }
        };
        let outcome = match status {
            "GREEN" => "PASS",
            "RED" => "FAIL",
            "SKIP" if name == "tests" => "N/A",
            "SKIP" => "NOT_RUN",
            _ => status,
        };
        if full {
            checks.push(serde_json::json!({
                "name":name,"status":outcome,"required":status!="SKIP",
                "exitCode":exit_code,"durationMs":started.elapsed().as_millis(),
                "reason":note,"evidence":"logs/gate/verify/summary.md"
            }));
        }
        let status = if full && outcome == "N/A" {
            "N/A"
        } else {
            status
        };
        let value = log
            .as_ref()
            .map_or_else(|| note.clone(), |l| format!("`{l}`"));
        rows.push(format!(
            "| {name} | {status} | {} s | {value} |",
            seconds.as_deref().unwrap_or("—")
        ));
        let time = seconds
            .filter(|v| v != "0")
            .map_or(String::new(), |v| format!(" ({v} s)"));
        let suffix = if note.is_empty() {
            String::new()
        } else {
            format!(" — {note}")
        };
        out.push(format!("{status:<5} {name}{time}{suffix}"));
        if matches!(status, "RED" | "NOT_RUN") {
            bad = true;
            if !errors.is_empty() {
                details.push(format!("### {name}\n\n```text\n{}\n```", errors.join("\n")))
            }
            out.extend(errors.iter().map(|e| format!("      {e}")));
            if let Some(l) = log {
                out.push(format!("      log: {l}"))
            }
        }
    }
    let verdict = if bad { "GATE RED" } else { "GATE GREEN" };
    rows.push(String::new());
    rows.extend(details);
    rows.extend([String::new(), verdict.into(), String::new()]);
    let summary = format!(
        "{}logs/gate/{label}/summary.md",
        scope::directories(cfg, key)[1]
    );
    fs::create_dir_all(Path::new(&summary).parent().unwrap()).map_err(|e| e.to_string())?;
    let body = rows.join("\n");
    fs::write(&summary, &body).map_err(|e| e.to_string())?;
    if full {
        verification::save(
            cfg,
            key,
            &serde_json::json!({"fingerprint":fingerprint,"checks":checks,"summaryHash":verification::summary_hash(&body)}),
        )?;
    }
    out.extend([format!("summary: {summary}"), verdict.into()]);
    Ok((bad.into(), out.join("\n")))
}
