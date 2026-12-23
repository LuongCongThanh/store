use crate::{config, state::items, Output, Value};
use regex::Regex;
use std::{collections::BTreeSet, fs, path::Path, process::Command};

pub fn git(args: &[&str]) -> Result<String, String> {
    let r = Command::new("git")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !r.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&r.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&r.stdout).into_owned())
}
pub fn changed(since: &str) -> Result<Vec<String>, String> {
    let mut files = BTreeSet::new();
    let mut add = |args: &[&str]| -> Result<(), String> {
        files.extend(git(args)?.split_terminator('\0').map(String::from));
        Ok(())
    };
    if git(&["rev-parse", "--verify", "HEAD"]).is_ok() {
        add(&[
            "diff",
            "--name-only",
            "-z",
            "--end-of-options",
            if since.is_empty() { "HEAD" } else { since },
            "--",
        ])?;
        add(&["diff", "--name-only", "-z", "--cached"])?;
    } else {
        add(&["ls-files", "-z"])?
    }
    add(&["ls-files", "-z", "--others", "--exclude-standard"])?;
    Ok(files.into_iter().collect())
}
pub fn directories(cfg: &Value, key: &str) -> [String; 3] {
    let dir = |at: &str, id: &str| format!("{}{id}/", config::folder(cfg, at).unwrap_or_default());
    [
        dir("/paths/tickets", key),
        dir("/paths/state", &key.to_lowercase()),
        dir("/paths/evidence", key),
    ]
}
/// The repository file the ticket is read from (`sources.ticket` of kind markdown or file); empty otherwise.
pub fn ticket_file(s: &Value) -> String {
    let source = &s["sources"]["ticket"];
    match source["kind"].as_str() {
        Some("markdown" | "file") => config::normalize(source["ref"].as_str().unwrap_or("")),
        _ => String::new(),
    }
}
/// The ticket's own folders plus the ticket retros: written by the flow, never reviewed code.
pub fn ticket_folders(cfg: &Value, key: &str) -> Vec<String> {
    let mut folders = directories(cfg, key).to_vec();
    folders.extend(config::ticket_retros(cfg));
    folders
}
pub fn test_pattern(cfg: &Value) -> Result<regress::Regex, String> {
    regress::Regex::new(config::string(cfg, "/testFilePattern")).map_err(|e| e.to_string())
}
pub fn section(text: &str, n: u8) -> String {
    let marker = format!("## {n}.");
    let end = Regex::new(r"^## [0-9]+\.").unwrap();
    text.lines()
        .skip_while(|l| {
            !l.strip_prefix(&marker)
                .is_some_and(|s| s.is_empty() || s.starts_with(char::is_whitespace))
        })
        .skip(1)
        .take_while(|l| !end.is_match(l))
        .collect::<Vec<_>>()
        .join("\n")
}
fn basename(f: &str) -> &str {
    f.rsplit('/').next().unwrap_or(f)
}
fn stem(f: &str) -> String {
    let name = basename(f);
    let s = name
        .split_once(".test.")
        .or_else(|| name.split_once(".spec."))
        .or_else(|| name.split_once("_test."))
        .or_else(|| name.split_once("_spec."))
        .map(|(a, b)| format!("{a}.{b}"))
        .unwrap_or_else(|| name.to_owned());
    let s = s.strip_prefix("test_").unwrap_or(&s);
    s.rsplit_once('.').map_or(s, |(a, _)| a).into()
}
pub fn accepted(s: &Value, f: &str) -> bool {
    items(&s["acceptedPreexisting"])
        .iter()
        .filter_map(Value::as_str)
        .any(|a| f == a || a.ends_with('/') && f.starts_with(a))
}
pub struct Report {
    pub problems: Vec<String>,
    shared: Vec<String>,
    counts: [usize; 5],
}
pub fn inspect(cfg: &Value, s: &Value, key: &str, since: &str) -> Result<Report, String> {
    let dirs = directories(cfg, key);
    let spec = format!("{}{key}-spec.md", dirs[0]);
    let plan = format!("{}{key}-plan.md", dirs[0]);
    if !Path::new(&spec).exists() || fs::metadata(&spec).map_err(|e| e.to_string())?.len() == 0 {
        return Err(format!("Missing {spec}"));
    }
    let read = |f: &str| fs::read_to_string(f).map_err(|e| e.to_string());
    let plan = if Path::new(&plan).exists() {
        read(&plan)?
    } else {
        String::new()
    };
    let planned = if plan.is_empty() {
        section(&read(&spec)?, 6)
    } else {
        format!("{}\n{}", section(&plan, 0), section(&plan, 1))
    };
    let files = changed(if since.is_empty() {
        s["sinceRef"].as_str().unwrap_or("")
    } else {
        since
    })?;
    let named = |f: &str| planned.contains(f) || planned.contains(basename(f));
    let stems: BTreeSet<_> = files.iter().filter(|f| named(f)).map(|f| stem(f)).collect();
    let requested: BTreeSet<_> = items(&s["userRequested"])
        .iter()
        .flat_map(|x| items(&x["files"]))
        .filter_map(Value::as_str)
        .map(|f| f.replace('\\', "/"))
        .collect();
    let mut shared = vec![];
    let mut problems = vec![];
    let mut counts = [0; 5];
    let test = test_pattern(cfg)?;
    let snapshot = Regex::new(r"(^|/)(__snapshots__|[^/]*-snapshots)/").unwrap();
    let adr = config::folder(cfg, "/paths/adr");
    let folders = ticket_folders(cfg, key);
    let plumbing = [
        "delivery.config.json".to_owned(),
        config::normalize(config::string(cfg, "/glossaryPath")),
        config::normalize(config::string(cfg, "/paths/retroQueue")),
    ];
    let ticket_file = ticket_file(s);
    for f in files {
        let matches = |at: &str| config::starts_with_any(cfg, at, &f);
        let is_shared = matches("/sharedPaths");
        let category = if accepted(s, &f) {
            4
        } else if named(&f) {
            if is_shared {
                3
            } else {
                0
            }
        } else if requested.contains(&f) {
            1
        } else if folders.iter().any(|p| f.starts_with(p))
            || adr.as_ref().is_some_and(|a| f.starts_with(a.as_str()))
            || plumbing.contains(&f)
            || f == ticket_file
            || matches("/localePaths")
            || matches("/e2ePaths")
            || snapshot.is_match(&f)
            || test.find(&f).is_some() && stems.contains(&stem(&f))
        {
            2
        } else if is_shared {
            3
        } else {
            problems.push(format!(
                "unplanned file {f}: add it to its AC's plan row, or revert it"
            ));
            continue;
        };
        if category == 3 {
            shared.push(f)
        }
        counts[category] += 1;
    }
    for f in &shared {
        if !named(f) {
            problems.push(format!("shared file {f} is not in the plan (needs G1)"))
        }
    }
    Ok(Report {
        problems,
        shared,
        counts,
    })
}
pub fn run(cfg: &Value, s: &Value, key: &str, since: &str) -> Output {
    let report = inspect(cfg, s, key, since)?;
    let mut lines: Vec<_> = report
        .shared
        .iter()
        .map(|f| format!("SHARED {f}"))
        .collect();
    lines.extend(report.problems.iter().map(|p| format!("FAIL scope: {p}")));
    let bad = !report.problems.is_empty();
    let counts = ["planned", "requested", "plumbing", "shared", "skipped"]
        .iter()
        .zip(report.counts)
        .map(|(k, n)| format!("{k} {n}"))
        .collect::<Vec<_>>()
        .join(" · ");
    lines.push(format!(
        "SCOPE {} ({counts})",
        if bad { "RED" } else { "OK" }
    ));
    Ok((bad.into(), lines.join("\n")))
}
