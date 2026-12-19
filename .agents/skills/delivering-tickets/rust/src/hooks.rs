//! Git and agent hooks, for every committer of a project that installed them. Git hooks: exit 0 accepts, anything else
//! rejects. Claude Code hooks: exit 2 keeps the agent working, so an internal error must use exit 1.
use crate::{
    config::{self, command, escape, pattern},
    gate, read_json,
    scope::git,
    shell, staged,
    state::word,
    Output, Value,
};
use regex::Regex;
use std::{
    collections::BTreeSet,
    env, fs,
    io::{IsTerminal, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub const USAGE: &str =
    "Usage: hook <commit-msg <file> | pre-commit | pre-push | track-edits | verify-on-stop>";
const MAX_FILES: usize = 50;
const OUTPUT_TAIL: usize = 4000;
/// Claude Code stops the hook itself after the 600 s of its settings entry.
const CHECK_TIMEOUT: Duration = Duration::from_secs(590);

pub fn run(args: &[String]) -> Output {
    let name = args.first().map_or("", String::as_str);
    match name {
        "commit-msg" => {
            let file = args.get(1).ok_or(USAGE)?;
            // Read before entering the project: git gives a path relative to the current folder.
            let message = fs::read(file).map_err(|e| format!("{file}: {e}"))?;
            let cfg = project_config()?;
            report(
                name,
                commit_message(&String::from_utf8_lossy(&message), &cfg)?,
            )
        }
        "pre-commit" => report(name, staged::hook(&project_config()?)?),
        "pre-push" => {
            let mut lines = stdin()?;
            if lines.trim().is_empty() {
                lines = framework_push().unwrap_or_default();
            }
            let ancestor = |a: &str, b: &str| git(&["merge-base", "--is-ancestor", a, b]).is_ok();
            report(name, push(&lines, &project_config()?, ancestor)?)
        }
        "track-edits" | "verify-on-stop" => {
            let code = stdin().and_then(|input| {
                let input = serde_json::from_str(&input).map_err(|_| "Invalid JSON on stdin")?;
                if name == "track-edits" {
                    track(&input).map(|()| 0)
                } else {
                    verify(&input)
                }
            });
            Ok((
                code.unwrap_or_else(|e| {
                    eprintln!("{name}: {e}");
                    1
                }),
                String::new(),
            ))
        }
        _ => Err(USAGE.into()),
    }
}
fn stdin() -> Result<String, String> {
    let mut bytes = vec![];
    let mut input = std::io::stdin();
    if !input.is_terminal() {
        input.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
fn report(hook: &str, problems: Vec<String>) -> Output {
    if problems.is_empty() {
        return Ok((0, String::new()));
    }
    eprintln!("✖ {hook} rejected:\n  - {}", problems.join("\n  - "));
    Ok((1, String::new()))
}
/// The nearest folder upwards with a config becomes the current one; without any, the shared defaults apply.
fn project_config() -> Result<Value, String> {
    let here = env::current_dir().map_err(|e| e.to_string())?;
    let root = here
        .ancestors()
        .find(|dir| dir.join("delivery.config.json").exists());
    if let Some(root) = root {
        env::set_current_dir(root).map_err(|e| e.to_string())?;
    }
    Ok(config::load()?.unwrap_or(Value::Null))
}

/// The keys of the tickets the project tracks: a markdown ticket's key is its file name, which no key pattern covers.
fn tracked_keys(cfg: &Value) -> Vec<String> {
    let folders = fs::read_dir(config::string(cfg, "/paths/state"));
    folders
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| read_json(&f.path().join("state.json")).ok()?)
        .filter_map(|state| Some(state["key"].as_str()?.to_string()))
        .collect()
}
fn subject(cfg: &Value, keys: &[String]) -> Result<regress::Regex, String> {
    let keys: String = keys.iter().map(|k| format!("|{}", escape(k))).collect();
    let format = config::string(cfg, "/git/commitFormat");
    let mut body = String::new();
    let mut at = 0;
    for part in Regex::new("<[^>]+>").unwrap().find_iter(format) {
        body += &escape(&format[at..part.start()]);
        body += &match part.as_str() {
            "<KEY>" => format!("(?:{}{keys})", config::string(cfg, "/git/keyPattern")),
            _ => r"\S.*".into(),
        };
        at = part.end();
    }
    pattern(&format!("^{body}{}$", escape(&format[at..])))
}
fn commit_message(raw: &str, cfg: &Value) -> Result<Vec<String>, String> {
    let lines: Vec<_> = raw.lines().filter(|l| !l.starts_with('#')).collect();
    let message = lines.join("\n");
    let message = message.trim();
    let first = message.lines().next().unwrap_or("");
    let mut problems = vec![];
    for source in config::strings(cfg, "/guards/attributionPatterns") {
        let found =
            regress::Regex::with_flags(source, "iu").map_err(|e| format!("{source}: {e}"))?;
        if found.find(message).is_some() {
            problems.push(format!(
                "the message mentions an AI tool or attribution (matched /{source}/): remove it"
            ));
            break;
        }
    }
    let exempt = pattern(config::string(cfg, "/git/exemptSubjectPattern"))?;
    if exempt.find(first).is_none() && subject(cfg, &tracked_keys(cfg))?.find(first).is_none() {
        let (format, key) = (
            config::string(cfg, "/git/commitFormat"),
            config::string(cfg, "/git/keyPattern"),
        );
        problems.push(format!(
            r#"subject "{first}" must match "{format}" (key: /{key}/, or the key of a ticket under paths.state)"#
        ))
    }
    Ok(problems)
}

/// `lines`: what git gives pre-push, "<local ref> <local sha> <remote ref> <remote sha>".
/// `ancestor(a, b)` is false when `a` is unknown locally.
fn push(
    lines: &str,
    cfg: &Value,
    ancestor: impl Fn(&str, &str) -> bool,
) -> Result<Vec<String>, String> {
    let zero = |sha: &str| !sha.is_empty() && sha.bytes().all(|b| b == b'0');
    let name = config::string(cfg, "/git/branchPattern");
    let allowed = pattern(name)?;
    let mut problems = vec![];
    for line in lines.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [_, local, remote_ref, remote] = fields[..] else {
            continue;
        };
        let Some(branch) = remote_ref.strip_prefix("refs/heads/") else {
            continue;
        };
        if config::strings(cfg, "/git/protectedBranches").contains(&branch) {
            problems.push(format!(
                "push to protected branch {branch}: open a pull request instead"
            ))
        } else if zero(local) {
            continue;
        } else if zero(remote) {
            if allowed.find(branch).is_none() {
                problems.push(format!(r#"new branch "{branch}" must match /{name}/; rename with git branch -m <new-name>"#))
            }
        } else if !ancestor(remote, local) {
            problems.push(format!(
                "force push to {branch} (the remote has commits this push would drop)"
            ))
        }
    }
    Ok(problems)
}
/// The pre-commit framework consumes stdin and describes the push in variables instead.
fn framework_push() -> Option<String> {
    let var = |name: &str| {
        env::var(format!("PRE_COMMIT_{name}"))
            .ok()
            .filter(|v| !v.is_empty())
    };
    let branch = var("REMOTE_BRANCH")?;
    let branch = branch.strip_prefix("refs/heads/").unwrap_or(&branch);
    let to = var("TO_REF").unwrap_or_else(|| "HEAD".into());
    let tracking = format!(
        "refs/remotes/{}/{branch}",
        var("REMOTE_NAME").unwrap_or_else(|| "origin".into())
    );
    let known = git(&["rev-parse", "--verify", "--quiet", &tracking]).ok();
    // why: FROM_REF is the remote commit for a known branch, but an ancestor the framework picked for a new one.
    let dropped =
        var("FROM_REF").filter(|from| git(&["merge-base", "--is-ancestor", from, &to]).is_err());
    let remote = dropped.or(known).unwrap_or_else(|| "0".into());
    Some(format!("HEAD {to} refs/heads/{branch} {}", remote.trim()))
}

/// The files an agent session edited, one JSON string per line, kept outside the repository.
fn edited_list(input: &Value) -> PathBuf {
    let session = input["session_id"].as_str().unwrap_or("none");
    let safe = Regex::new(r"[^A-Za-z0-9_-]")
        .unwrap()
        .replace_all(session, "_");
    env::temp_dir().join(format!("delivery-edits-{safe}.jsonl"))
}
fn track(input: &Value) -> Result<(), String> {
    let Some(file) = input["tool_input"]["file_path"].as_str() else {
        return Ok(());
    };
    let line = format!("{}\n", Value::from(file));
    let options = fs::File::options()
        .create(true)
        .append(true)
        .open(edited_list(input));
    options
        .and_then(|mut f| f.write_all(line.as_bytes()))
        .map_err(|e| e.to_string())
}
fn verify(input: &Value) -> Result<u8, String> {
    if input["stop_hook_active"] == true {
        return Ok(0);
    }
    let given = env::var("CLAUDE_PROJECT_DIR")
        .ok()
        .filter(|v| !v.is_empty());
    let root = given.unwrap_or_else(|| word(&input["cwd"]).into());
    if !root.is_empty() {
        env::set_current_dir(&root).map_err(|e| format!("{root}: {e}"))?;
    }
    let cfg = config::load()?.unwrap_or(Value::Null);
    let here = Path::new(".").canonicalize().map_err(|e| e.to_string())?;
    let code = Regex::new(r"\.(c|m)?[jt]sx?$|\.(py|go|rb|rs|java|kt|cs|php|vue|svelte)$").unwrap();
    let list = edited_list(input);
    let files: BTreeSet<_> = fs::read_to_string(&list)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<String>(l).ok())
        .filter_map(|f| {
            let file = Path::new(&f).canonicalize().ok()?;
            Some(
                file.strip_prefix(&here)
                    .ok()?
                    .to_string_lossy()
                    .replace('\\', "/"),
            )
        })
        .filter(|f| code.is_match(f))
        .collect();
    let skipped = files.len().saturating_sub(MAX_FILES);
    let files: Vec<_> = files.into_iter().take(MAX_FILES).collect();
    let mut failures = vec![];
    if !files.is_empty() {
        shell::check_names(&files)?;
        let run = |command: &str, files: &[String]| {
            shell::capture(
                &shell::fill(command, files)?,
                CHECK_TIMEOUT,
                &[("FORCE_COLOR", "0")],
            )
            .map_err(|e| e.to_string())
        };
        if let Some(lint) = command(&cfg, "lintFiles") {
            let lint = run(lint, &files)?;
            if !lint.ok {
                failures.push(("lint".to_string(), lint.stdout + &lint.stderr))
            }
        }
        let tests = gate::tests(&cfg, &files)?;
        if let Some(command) = command(&cfg, "testFiles").filter(|_| !tests.is_empty()) {
            let result = run(command, &tests)?;
            if !result.ok {
                failures.push((
                    format!("tests ({} file(s))", tests.len()),
                    result.stderr + &result.stdout,
                ))
            }
        }
    }
    if failures.is_empty() {
        let _ = fs::remove_file(list);
        return Ok(0);
    }
    let more = if skipped > 0 {
        format!(" ({skipped} more not checked)")
    } else {
        String::new()
    };
    eprintln!(
        "verify-on-stop: checks failed for {} edited file(s){more}.",
        files.len()
    );
    eprintln!(
        "Fix them before reporting the task as done, or tell the user why they cannot be fixed:"
    );
    for (name, output) in failures {
        let output = output.trim();
        let start = output
            .char_indices()
            .rev()
            .nth(OUTPUT_TAIL - 1)
            .map_or(0, |(i, _)| i);
        eprintln!("\n## {name}\n{}", &output[start..]);
    }
    Ok(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_subject_follows_the_format_literally() {
        let cfg = json!({"git":{"commitFormat":"<type>(<KEY>): <text>.","keyPattern":"A|B"}});
        let ok = |s: &str| subject(&cfg, &[]).unwrap().find(s).is_some();
        assert!(ok("fix(A): total.") && ok("fix(B): total."));
        assert!(!ok("fix(C): total.") && !ok("fix(A): total!") && !ok("(A): total."));
        assert!(subject(&json!({"git":{"keyPattern":"("}}), &[]).is_err());
    }

    #[test]
    fn malformed_push_lines_are_ignored() {
        let none = |lines: &str| push(lines, &Value::Null, |_, _| false).unwrap().is_empty();
        assert!(none("") && none("refs/heads/main") && none("\n \n"));
        assert_eq!(
            push("a b refs/heads/main c", &Value::Null, |_, _| true)
                .unwrap()
                .len(),
            1
        );
    }
}
