use crate::{
    config,
    scope::{git, test_pattern, ticket_folders},
    state::{items, SECRETS},
    Output, Value,
};
use regex::Regex;
use std::fs;

fn glob(pattern: &str) -> Result<Regex, String> {
    let mut chars = pattern.chars().peekable();
    let mut r = if pattern.contains('/') {
        "^"
    } else {
        "(?:^|/)"
    }
    .to_string();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.next_if_eq(&'*').is_some() => {
                r.push_str(if chars.next_if_eq(&'/').is_some() {
                    "(?:.*/)?"
                } else {
                    ".*"
                })
            }
            '*' => r.push_str("[^/]*"),
            '?' => r.push_str("[^/]"),
            _ => r.push_str(&regex::escape(&c.to_string())),
        }
    }
    Regex::new(&(r + "$")).map_err(|e| e.to_string())
}
pub fn run(cfg: &Value, s: &Value, key: &str, fix: bool) -> Output {
    let (mut lines, errors, count) = inspect(cfg, s, Some(key), fix)?;
    let failed = !errors.is_empty();
    lines.extend(errors.iter().map(|e| format!("FAIL staged: {e}")));
    lines.push(if failed {
        "STAGED RED".into()
    } else {
        format!("STAGED OK ({count} files)")
    });
    Ok((failed.into(), lines.join("\n")))
}
pub fn hook(cfg: &Value) -> Result<Vec<String>, String> {
    inspect(cfg, &Value::Null, None, false).map(|(_, errors, _)| errors)
}
fn inspect(
    cfg: &Value,
    s: &Value,
    key: Option<&str>,
    fix: bool,
) -> Result<(Vec<String>, Vec<String>, usize), String> {
    let names = git(&[
        "diff",
        "--cached",
        "--name-only",
        "-z",
        "--diff-filter=ACMR",
    ])?;
    let files: Vec<_> = names.split_terminator('\0').collect();
    let dirs = ticket_folders(cfg, key.unwrap_or(""));
    let test = test_pattern(cfg)?;
    let limit = config::number(cfg, "/evidence/maxFileMB");
    let secret = config::strings(cfg, "/guards/secretPaths")
        .into_iter()
        .map(glob)
        .collect::<Result<Vec<_>, _>>()?;
    let forbidden = config::strings(cfg, "/guards/forbiddenTestPatterns")
        .into_iter()
        .map(regress::Regex::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let mut generated = vec![];
    let mut errors = vec![];
    for &file in &files {
        if secret.iter().any(|p| p.is_match(file)) {
            errors.push(format!("secret file staged: {file}"))
        }
        if config::starts_with_any(cfg, "/guards/generatedPaths", file) {
            if fix {
                generated.push(file)
            } else {
                errors.push(format!("generated output staged: {file}"))
            }
        }
        let size = fs::metadata(file).map_or(0, |m| m.len()) as f64 / 1048576.;
        if key.is_some()
            && size > limit
            && !items(&s["approvedLargeFiles"]).iter().any(|x| x == file)
        {
            errors.push(format!(
                "{file} is {size:.1} MB (> {limit} MB) and not approved at G2"
            ))
        }
        let scan = key.is_some() && dirs.iter().any(|dir| file.starts_with(dir));
        let is_test = test.find(file).is_some();
        if scan || is_test {
            let body = git(&["show", &format!(":{file}")])?;
            if body.contains('\0') {
                continue;
            }
            if scan && SECRETS.is_match(&body) {
                errors.push(format!("token-shaped text in {file}"))
            }
            // why: a skip already on the base is not this change's; only the lines this commit adds can focus or skip a test.
            if is_test {
                let lines = added(file)?;
                if forbidden.iter().any(|p| p.find(&lines).is_some()) {
                    errors.push(format!("focused or skipped test in {file}"))
                }
            }
        }
    }
    let mut lines = vec![];
    if !generated.is_empty() {
        let mut args = vec!["--literal-pathspecs", "restore", "--staged", "--"];
        args.extend(&generated);
        git(&args)?;
        lines.push(format!("UNSTAGED {} generated file(s)", generated.len()));
    }
    Ok((lines, errors, files.len()))
}
/// The lines the index adds to a file, one per line, without the leading `+`.
fn added(file: &str) -> Result<String, String> {
    let diff = git(&[
        "--literal-pathspecs",
        "diff",
        "--cached",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        "--",
        file,
    ])?;
    Ok(diff
        .lines()
        .filter(|l| !l.starts_with("+++"))
        .filter_map(|l| l.strip_prefix('+'))
        .collect::<Vec<_>>()
        .join("\n"))
}
pub fn titles(cfg: &Value, base: &str) -> Output {
    let test = test_pattern(cfg)?;
    let title=Regex::new(r"^\+\s*(?:(?:it|test|describe)(?:\.each\([^)]*\))?\s*\(|def test_\w+|func Test\w+|async def test_\w+)").unwrap();
    let diff = git(&[
        "-c",
        "core.quotePath=false",
        "diff",
        "-U0",
        "--no-color",
        "--end-of-options",
        base,
        "--",
    ])?;
    let mut file = None;
    let mut result = vec![];
    let mut heading = None;
    for line in diff.lines() {
        if let Some(f) = line.strip_prefix("+++ ") {
            let f = f.strip_suffix('\t').unwrap_or(f);
            let f = f.strip_prefix("b/").unwrap_or(f);
            let e2e = config::starts_with_any(cfg, "/e2ePaths", f);
            file = (f != "/dev/null" && (test.find(f).is_some() || e2e)).then_some(f);
        } else if let Some(name) = file.filter(|_| title.is_match(line)) {
            if heading != file {
                if heading.is_some() {
                    result.push(String::new())
                }
                result.push(format!("## {name}"));
                heading = file;
            }
            result.push(line[1..].trim().into());
        }
    }
    Ok((0, result.join("\n")))
}
