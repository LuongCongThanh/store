use crate::{
    config,
    docs::{expand, read, table},
    project::atomic,
    read_json,
    scope::{directories, section},
    state::{items, text},
    workflow::now,
    Args, Output, Value,
};
use regex::Regex;
use serde_json::json;
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path, PathBuf},
};
use unicode_normalization::UnicodeNormalization;

fn slug(s: &str, length: usize) -> String {
    let ascii = s
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .collect::<String>()
        .to_lowercase()
        .replace('đ', "d");
    let result = Regex::new("[^a-z0-9]+").unwrap().replace_all(&ascii, "-");
    result
        .trim_matches('-')
        .chars()
        .take(length)
        .collect::<String>()
        .trim_end_matches('-')
        .into()
}
fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
fn safe(path: &Path) -> Result<(), String> {
    let mut prefix = PathBuf::new();
    for part in path.components() {
        if !matches!(part, Component::Normal(_) | Component::CurDir) {
            return Err(format!("Invalid evidence path {}", path.display()));
        }
        prefix.push(part);
        if prefix.is_symlink() {
            return Err(format!("Refusing evidence symlink {}", prefix.display()));
        }
    }
    Ok(())
}
fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    safe(dir)?;
    let mut all = vec![];
    for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = item.map_err(|e| e.to_string())?.path();
        if path.is_symlink() {
            return Err(format!("Refusing evidence symlink {}", path.display()));
        }
        if path.is_dir() {
            all.extend(files(&path)?)
        } else {
            all.push(path)
        }
    }
    all.sort();
    Ok(all)
}
fn tests<'a>(suite: &'a Value, out: &mut Vec<(&'a str, &'a Value)>) {
    for spec in items(&suite["specs"]) {
        for case in items(&spec["tests"]) {
            if let Some(last) = items(&case["results"]).last() {
                out.push((text(&spec["title"]), last))
            }
        }
    }
    for child in items(&suite["suites"]) {
        tests(child, out)
    }
}
/// Vitest and Jest JSON (`testResults`); tests that did not run are left out.
fn runner_tests<'a>(report: &'a Value, out: &mut Vec<(&'a str, &'a Value)>) {
    for case in items(&report["testResults"])
        .iter()
        .flat_map(|file| items(&file["assertionResults"]))
    {
        if matches!(text(&case["status"]), "passed" | "failed") {
            out.push((text(&case["title"]), case))
        }
    }
}
/// Failures for the tests of Vitest and Jest files that failed outside a test (an import, `beforeAll`), by title or id.
// why: such a file reports its tests as skipped or not at all, and the PASS of an earlier run would stay as proof.
fn unrun_tests(report: &Value, ids: &[&String], out: &mut Vec<String>) -> Vec<(String, Value)> {
    let mut failed = vec![];
    for file in items(&report["testResults"]) {
        let cases = items(&file["assertionResults"]);
        if file["status"] != "failed" || cases.iter().any(|c| c["status"] == "failed") {
            continue;
        }
        let name = text(&file["name"]);
        let message = match text(&file["message"]) {
            "" => "the test file failed to run",
            message => message,
        };
        out.push(format!(
            "WARN test file failed: {}: {}",
            posix(Path::new(name)),
            first_line(message)
        ));
        let titles: Vec<_> = if cases.is_empty() {
            let source = fs::read_to_string(name).unwrap_or_default();
            ids.iter()
                .filter(|id| names(&source, id))
                .map(|id| id.to_string())
                .collect()
        } else {
            cases
                .iter()
                .filter(|c| matches!(text(&c["status"]), "skipped" | "pending"))
                .map(|c| text(&c["title"]).to_owned())
                .collect()
        };
        let case = json!({"status":"failed","failureMessages":[message]});
        failed.extend(titles.into_iter().map(|title| (title, case.clone())));
    }
    failed
}
/// Whether the source names the test id as a whole word.
fn names(source: &str, id: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || "-_".contains(c);
    source
        .match_indices(id)
        .any(|(at, _)| !source[..at].ends_with(part) && !source[at + id.len()..].starts_with(part))
}
/// The first line of an error, without colours, short enough for a table cell.
fn first_line(error: &str) -> String {
    let ansi = Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    let plain = ansi.replace_all(error, "");
    let line = plain.lines().next().unwrap_or("").trim();
    line.chars().take(160).collect()
}
fn media(result: &Value, prefix: &str, dir: &Path) -> Result<Vec<String>, String> {
    let mut step = 0;
    let mut names = vec![];
    for item in items(&result["attachments"]) {
        let Some(path) = item["path"].as_str() else {
            continue;
        };
        let suffix = match text(&item["name"]) {
            "screenshot" => "final.png".into(),
            "trace" => "trace.zip".into(),
            "video" => "video.webm".into(),
            n if n.starts_with("step-") => {
                step += 1;
                format!("{step:02}-{}.png", slug(&n[5..], 40))
            }
            _ => continue,
        };
        if !Path::new(path).is_file() {
            continue;
        }
        let name = format!("{prefix}_{suffix}");
        let dest = dir.join(&name);
        safe(&dest)?;
        fs::copy(path, dest).map_err(|e| e.to_string())?;
        names.push(name);
    }
    Ok(names)
}
fn acs(s: &str) -> Result<Vec<u64>, String> {
    Ok(expand(s, true)?
        .iter()
        .filter_map(|id| id[2..].parse().ok())
        .collect())
}
fn index(key: &str, rows: &mut [Value]) -> String {
    let sort = |r: &Value| {
        format!(
            "{} {} {}",
            text(&r["ac"]),
            text(&r["kind"]),
            text(&r["test"])
        )
        .to_lowercase()
    };
    rows.sort_by_key(sort);
    let mut body=format!("# {key}: evidence index\n\nGenerated by collect-evidence. One row per test; file names say what each file shows.\n\n| AC | Test | Kind | Result | First error | Files | Folder |\n| --- | --- | --- | --- | --- | --- | --- |\n");
    let cell = |s: &str| {
        if s.is_empty() {
            "—".into()
        } else {
            s.replace('|', "\\|")
        }
    };
    for r in rows {
        let names = items(&r["files"])
            .iter()
            .map(text)
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | `{}` |\n",
            text(&r["ac"]),
            cell(text(&r["test"])),
            text(&r["kind"]),
            text(&r["result"]),
            cell(text(&r["error"])),
            cell(&names),
            text(&r["folder"])
        ));
    }
    body
}

// Only remove an owned test run directly below <kind>/<AC>. An unrelated
// meta.json, link or malformed row must never turn its parent into a prune target.
fn owned(rel: &Path, meta: &Value) -> bool {
    let parts: Vec<_> = rel.iter().filter_map(|p| p.to_str()).collect();
    parts.len() == 3
        && matches!(parts[0], "real" | "e2e")
        && meta["kind"] == parts[0]
        && meta["ac"] == parts[1]
        && meta["test"]
            .as_str()
            .is_some_and(|id| slug(id, 80) == parts[2])
}
fn clear_run(dir: &Path, meta: &Value) -> Result<(), String> {
    safe(dir)?;
    for file in items(&meta["files"]).iter().filter_map(Value::as_str) {
        if Path::new(file).file_name().and_then(|x| x.to_str()) != Some(file) {
            return Err("Invalid media filename".into());
        }
        let path = dir.join(file);
        safe(&path)?;
        if path.is_file() {
            fs::remove_file(path).map_err(|e| e.to_string())?
        }
    }
    fs::remove_file(dir.join("meta.json")).map_err(|e| e.to_string())?;
    if fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .next()
        .is_none()
    {
        fs::remove_dir(dir).map_err(|e| e.to_string())?
    }
    Ok(())
}

pub fn run(cfg: &Value, key: &str, a: &Args) -> Output {
    let kind = match a.get("kind") {
        "" => "e2e",
        v @ ("e2e" | "real") => v,
        _ => return Err("--kind must be e2e or real".into()),
    };
    let [tickets, state, evidence] = directories(cfg, key);
    let root = Path::new(&evidence);
    let map_path = format!("{state}evidence-map.json");
    let Some(map) = read_json(Path::new(&map_path))? else {
        return Ok((
            1,
            format!("MISSING {map_path}: write the test → AC map (phase 2)"),
        ));
    };
    let mapping = map.as_object().ok_or("Invalid evidence map")?;
    safe(root)?;
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    files(root)?;
    let mut output = vec![];
    let mut green = false;
    let mut steps = String::new();
    for label in ["verify", "test-real"] {
        let source = format!("{state}logs/gate/{label}/summary.md");
        if let Some(log) = read(&source)? {
            let dir = root.join("logs");
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            fs::copy(&source, dir.join(format!("{label}-summary.md")))
                .map_err(|e| e.to_string())?;
            if label == "verify" {
                green = log.contains("GATE GREEN");
                steps = log
            }
        } else if label == "verify" {
            output.push("WARN no verify gate summary: run slice-gate --label verify first".into())
        }
    }
    let id_regex = Regex::new(r"^\[?([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+)[\]:(\s]").unwrap();
    let file_key = Regex::new(r"(?i)[\\/]|[.][a-z0-9]+$").unwrap();
    fn step(k: &str) -> Option<&str> {
        k.strip_prefix("step:").map(str::trim)
    }
    let ids: Vec<_> = mapping
        .keys()
        .filter(|k| !file_key.is_match(k) && step(k).is_none())
        .collect();
    let at = now();
    let mut unmapped = vec![];
    for input in a.all("results") {
        let report = read_json(Path::new(input))?.ok_or_else(|| format!("Missing {input}"))?;
        let mut results = vec![];
        tests(&report, &mut results);
        runner_tests(&report, &mut results);
        let unrun = unrun_tests(&report, &ids, &mut output);
        results.extend(unrun.iter().map(|(title, case)| (title.as_str(), case)));
        for (title, r) in results {
            let id = if mapping.contains_key(title) {
                title
            } else {
                id_regex
                    .captures(title)
                    .and_then(|m| m.get(1))
                    .map_or("", |m| m.as_str())
            };
            let Some(ac) = map[id].as_str() else {
                unmapped.push(title.chars().take(80).collect::<String>());
                continue;
            };
            let name = slug(id, 80);
            if ac.is_empty() || ac.contains(['/', '\\', ':']) || name.is_empty() {
                return Err("Invalid evidence folder".into());
            }
            let rel = Path::new(kind).join(ac).join(name);
            let folder = root.join(&rel);
            safe(&folder)?;
            let metadata = folder.join("meta.json");
            if let Some(old) = read_json(&metadata)? {
                if !owned(&rel, &old) || old["test"] != id {
                    return Err(format!(
                        "Conflicting evidence directory {}",
                        folder.display()
                    ));
                }
                clear_run(&folder, &old)?;
            }
            fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let short = id_regex.replace(title, "");
            let label = if short.trim().is_empty() {
                title
            } else {
                short.trim()
            };
            let prefix = format!("{key}_{ac}_{}-{}", slug(id, 30), slug(label, 40));
            let names = if cfg["evidence"]["media"] == true {
                media(r, &prefix, &folder)?
            } else {
                vec![]
            };
            let status = if r["status"] == "passed" {
                "PASS"
            } else {
                "FAIL"
            };
            let err = r["errors"][0]["message"]
                .as_str()
                .or_else(|| r["error"]["message"].as_str())
                .or_else(|| r["failureMessages"][0].as_str())
                .unwrap_or("");
            let error = first_line(err);
            let seconds = (r["duration"].as_f64().unwrap_or(0.) / 100.).round() / 10.;
            let secs = if seconds.fract() == 0. {
                json!(seconds as i64)
            } else {
                json!(seconds)
            };
            atomic(
                &metadata,
                &json!({"ac":ac,"test":id,"title":title,"kind":kind,"result":status,"error":error,"seconds":secs,"files":names,"collectedAt":at}),
            )?;
            output.push(format!("{status} {}", posix(&rel)))
        }
    }
    let mut live = HashSet::new();
    let spec = read(&format!("{tickets}{key}-spec.md"))?.unwrap_or_default();
    let removed = Regex::new(r"(?i)^removed\b").unwrap();
    for row in table(&section(&spec, 2)) {
        if !removed.is_match(row.get("short")) && !removed.is_match(row.get("owner")) {
            live.extend(acs(row.get("ac"))?)
        }
    }
    let mut rows = vec![];
    let mut stale = vec![];
    for file in files(root)?
        .iter()
        .filter(|p| p.file_name().is_some_and(|f| f == "meta.json"))
    {
        let dir = file.parent().unwrap();
        let rel = dir.strip_prefix(root).map_err(|e| e.to_string())?;
        let mut r = read_json(file)?.ok_or("Missing meta.json")?;
        if !owned(rel, &r) {
            continue;
        }
        let ids = acs(text(&r["ac"]))?;
        if !live.is_empty() && !ids.is_empty() && !ids.iter().any(|id| live.contains(id)) {
            clear_run(dir, &r)?;
            output.push(format!("removed (AC not in spec) {}", posix(rel)));
        } else if map[text(&r["test"])] == r["ac"] {
            r["folder"] = json!(format!("{}/", posix(rel)));
            rows.push(r)
        } else {
            stale.push(posix(rel))
        }
    }
    for (name, ac) in mapping {
        // A command the verify gate ran (config commands or projectScripts) proves an AC on its own.
        if let Some(gate_step) = step(name) {
            let status = steps.lines().find_map(|l| {
                let cells: Vec<_> = l.split('|').map(str::trim).collect();
                (cells.len() > 2 && cells[1] == gate_step).then(|| cells[2].to_owned())
            });
            let error = match status.as_deref() {
                Some("GREEN") => String::new(),
                Some(other) => format!("step {gate_step} is {other} in the verify gate"),
                None => format!("step {gate_step} did not run in the verify gate"),
            };
            let result = if error.is_empty() { "PASS" } else { "FAIL" };
            rows.push(json!({"ac":ac,"test":name,"kind":"step","result":result,"error":error,"files":[],"folder":"logs/"}));
            continue;
        }
        if !file_key.is_match(name) {
            continue;
        }
        let error = if !Path::new(name).exists() {
            "test file not found"
        } else if !green {
            "verify gate not green"
        } else {
            ""
        };
        let status = if error.is_empty() { "PASS" } else { "FAIL" };
        rows.push(json!({"ac":ac,"test":name,"kind":"unit","result":status,"error":error,"files":[],"folder":"logs/"}));
    }
    fs::write(root.join("INDEX.md"), index(key, &mut rows)).map_err(|e| e.to_string())?;
    output.push(format!(
        "INDEX: {evidence}INDEX.md ({} rows, {} FAIL)",
        rows.len(),
        rows.iter().filter(|r| r["result"] != "PASS").count()
    ));
    if !stale.is_empty() {
        output.push(format!(
            "kept, not indexed (test left evidence-map.json or moved AC): {}",
            stale.join(" | ")
        ))
    }
    if !unmapped.is_empty() {
        output.push(format!(
            "unmapped (not collected): {}",
            unmapped.join(" | ")
        ))
    }
    let limit = config::number(cfg, "/evidence/maxFileMB");
    for f in files(root)? {
        let size = f.metadata().map_err(|e| e.to_string())?.len() as f64 / 1048576.;
        if size > limit {
            output.push(format!(
                "LARGE {} {size:.1} MB: ask the user before committing it",
                posix(&f)
            ))
        }
    }
    Ok((0, output.join("\n")))
}
