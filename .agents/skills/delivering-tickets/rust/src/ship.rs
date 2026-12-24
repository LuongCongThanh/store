use crate::{
    config,
    scope::{accepted, git},
    state::{items, text},
    Output, Value,
};
use chrono::DateTime;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

fn slug(title: &str) -> String {
    let ascii = title
        .to_lowercase()
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .collect::<String>()
        .replace('đ', "d");
    Regex::new("[^a-z0-9]+")
        .unwrap()
        .replace_all(&ascii, "-")
        .trim_matches('-')
        .chars()
        .take(40)
        .collect()
}
/// The tracker's id that starts a slug key: `107` in `107-shared-store` with `git.keyPattern` `\d+`.
fn short_id<'a>(cfg: &Value, key: &'a str) -> Result<Option<&'a str>, String> {
    let pattern = config::pattern(config::string(cfg, "/git/keyPattern"))?;
    Ok(pattern
        .find(key)
        .map(|m| m.range())
        .filter(|r| r.start == 0 && r.end > 0 && key[r.end..].starts_with(['-', '_']))
        .map(|r| &key[r])
        // A part without a digit is an ordinary word, as in `login-form`.
        .filter(|id| id.bytes().any(|b| b.is_ascii_digit())))
}
fn subject_pattern(template: &str, key: &str, id: Option<&str>) -> Result<Regex, String> {
    let mut out = String::from("^");
    let mut index = 0;
    for m in Regex::new("<[^>]+>").unwrap().find_iter(template) {
        out.push_str(&regex::escape(&template[index..m.start()]));
        if m.as_str() == "<KEY>" {
            let names: Vec<_> = [Some(key), id]
                .into_iter()
                .flatten()
                .map(regex::escape)
                .collect();
            out.push_str(&format!("(?:{})", names.join("|")))
        } else {
            out.push_str(".+")
        }
        index = m.end();
    }
    out.push_str(&regex::escape(&template[index..]));
    Regex::new(&(out + "$")).map_err(|e| e.to_string())
}
fn exists(r: &str) -> bool {
    git(&["rev-parse", "--verify", "--quiet", "--end-of-options", r]).is_ok()
}
fn ancestor(r: &str) -> bool {
    git(&["merge-base", "--is-ancestor", r, "HEAD"]).is_ok()
}
/// Finds the ticket key, or the id it starts with, as a whole word.
// why: a bare number is also a duration or a count, so a numeric id needs the form of a reference. It may still be a
// pull request's number: use this only with a second sign, such as the author date or a commit the base lacks.
fn key_token(key: &str, id: Option<&str>) -> Result<Regex, String> {
    let word = |s: &str| {
        format!(
            r"(?:^|[^\p{{L}}\p{{N}}_-]){}(?:$|[^\p{{L}}\p{{N}}_-])",
            regex::escape(s)
        )
    };
    let mut any = vec![word(key)];
    if let Some(id) = id {
        if id.bytes().all(|b| b.is_ascii_digit()) {
            any.push(word(&format!("#{id}")));
            any.push(format!(r"\({id}\)|\[{id}\]|^{id}:"))
        } else {
            any.push(word(id))
        }
    }
    Regex::new(&any.join("|")).map_err(|e| e.to_string())
}
/// The commit on HEAD that an entry of `state.commits` stands for, or None when history lost it.
// why: the state is part of the commit it describes, so it can never hold that commit's final sha. An amend or a
// rebase changes the sha and keeps the author date, which identifies the commit in every clone.
pub fn on_head(cfg: &Value, commit: &Value, key: &str) -> Option<String> {
    let sha = text(&commit["sha"]);
    if (7..=40).contains(&sha.len()) && sha.bytes().all(|b| b.is_ascii_hexdigit()) && ancestor(sha)
    {
        return Some(sha.into());
    }
    let authored = DateTime::parse_from_rfc3339(commit["date"].as_str()?)
        .ok()?
        .timestamp()
        .to_string();
    let id = short_id(cfg, key).ok()?;
    let token = key_token(key, id).ok()?;
    let log = git(&[
        "log",
        "--fixed-strings",
        &format!("--grep={}", id.unwrap_or(key)),
        "--format=%H %at %s",
        "HEAD",
        "--",
    ])
    .ok()?;
    let mut same = log.lines().filter_map(|row| {
        let mut parts = row.splitn(3, ' ');
        let (sha, at, subject) = (parts.next()?, parts.next()?, parts.next()?);
        (at == authored && token.is_match(subject)).then(|| sha.to_string())
    });
    // Two candidates: a guess could name the wrong commit.
    same.next().filter(|_| same.next().is_none())
}
/// The files of the ticket's commits; a commit that history lost is skipped.
pub fn committed(cfg: &Value, s: &Value, key: &str) -> Vec<String> {
    let hex = |sha: &&str| !sha.is_empty() && sha.bytes().all(|b| b.is_ascii_hexdigit());
    items(&s["commits"])
        .iter()
        .filter_map(|c| {
            on_head(cfg, c, key).or_else(|| c["sha"].as_str().filter(hex).map(String::from))
        })
        .filter_map(|sha| git(&["show", "--name-only", "-z", "--format=", &sha]).ok())
        .flat_map(|names| {
            names
                .split_terminator('\0')
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect()
}
fn commits(
    lines: &mut Vec<String>,
    cfg: &Value,
    s: &Value,
    key: &str,
    branch: &str,
    on_origin: bool,
) -> Result<(), String> {
    let format = config::string(cfg, "/git/commitFormat");
    let id = short_id(cfg, key)?;
    let subject = subject_pattern(format, key, id)?;
    let mut stale = vec![];
    let mut known = vec![];
    for c in items(&s["commits"]) {
        match on_head(cfg, c, key) {
            Some(sha) => known.push(sha),
            None => stale.push(text(&c["sha"])),
        }
    }
    if !stale.is_empty() {
        lines.push(format!(
            "FAIL commits: not on HEAD (rebased or squashed?): {}",
            stale.join(", ")
        ))
    }
    for sha in &known {
        let log = git(&["log", "-1", "--format=%s", sha])?;
        if !subject.is_match(log.trim()) {
            lines.push(format!(
                "FAIL commits: {} subject \"{}\" does not match {format}",
                &sha[..7],
                log.trim()
            ))
        }
    }
    let base = config::string(cfg, "/git/baseBranch");
    let remote = format!("origin/{base}");
    let has_remote = exists(&remote);
    let base_ref = if has_remote {
        Some(remote.clone())
    } else if exists(base) {
        Some(base.to_string())
    } else {
        None
    };
    let upstream = if on_origin {
        Some(format!("origin/{branch}"))
    } else {
        base_ref.clone()
    };
    if let Some(upstream) = upstream {
        let token = key_token(key, id)?;
        let mut range = vec![
            "log".to_string(),
            "--format=%H %s".into(),
            "--end-of-options".into(),
            format!("{upstream}..HEAD"),
        ];
        // why: after a rebase onto the base, origin/<branch> is behind and the base's new commits sit in the range.
        if let Some(base_ref) = base_ref.filter(|b| *b != upstream) {
            range.push(format!("^{base_ref}"))
        }
        range.push("--".into());
        let log = git(&range.iter().map(String::as_str).collect::<Vec<_>>())?;
        let mut foreign = vec![];
        for row in log.lines() {
            let Some((sha, msg)) = row.split_once(' ') else {
                continue;
            };
            if !known.iter().any(|s| sha.starts_with(s.as_str()))
                && !token.is_match(msg)
                && !msg.starts_with("Merge ")
                && !msg.starts_with("Revert ")
            {
                foreign.push(format!("{} {msg}", &sha[..7]))
            }
        }
        if !foreign.is_empty() {
            lines.push(format!(
                "FAIL commits: commits on the branch that are not this ticket's: {}",
                foreign.join("; ")
            ))
        }
    }
    if has_remote && !ancestor(&remote) {
        lines.push(format!("WARN base: {remote} is not merged into {branch}"))
    }
    Ok(())
}
pub fn run(cfg: &Value, s: &Value, key: &str, branch_only: bool) -> Output {
    if s.is_null() && !branch_only {
        return Err(format!("Missing state for {key}"));
    }
    let mut lines = vec![];
    let current = git(&["branch", "--show-current"])?;
    let branch = current.trim();
    let on_origin = exists(&format!("origin/{branch}"));
    let protected = config::strings(cfg, "/git/protectedBranches").contains(&branch);
    let pattern = config::string(cfg, "/git/branchPattern");
    let suggested = format!("feat/{key}-{}", slug(s["title"].as_str().unwrap_or("work")));
    if !branch_only && s["branch"] != branch {
        lines.push(format!(
            "FAIL branch: on {}, the ticket's integration branch is {}",
            if branch.is_empty() {
                "(detached)"
            } else {
                branch
            },
            text(&s["branch"])
        ))
    }
    if branch.is_empty() {
        lines.push("FAIL branch: no branch checked out".into())
    } else if protected {
        lines.push(format!("FAIL branch: {branch} is protected: work on an integration branch (suggest {suggested})"))
    } else if !on_origin
        && regress::Regex::new(pattern)
            .map_err(|e| e.to_string())?
            .find(branch)
            .is_none()
    {
        lines.push(format!(
            "FAIL branch: branch {branch} does not match {pattern}: rename to {suggested}"
        ))
    }
    if !branch_only {
        commits(&mut lines, cfg, s, key, branch, on_origin)?;
        let raw = git(&["status", "--porcelain=v1", "-z"])?;
        let mut records = raw.split_terminator('\0');
        let mut dirty = vec![];
        while let Some(r) = records.next() {
            let file = r.get(3..).ok_or("Malformed Git status")?;
            if !accepted(s, file) {
                dirty.push(file)
            }
            if r[..2].contains(['R', 'C']) {
                records.next();
            }
        }
        if !dirty.is_empty() {
            let extra = if dirty.len() > 10 {
                format!(" (+{})", dirty.len() - 10)
            } else {
                String::new()
            };
            lines.push(format!(
                "WARN tree: uncommitted files: {}{extra}",
                dirty[..10.min(dirty.len())].join(", ")
            ))
        }
    }
    let bad = lines.iter().any(|l| l.starts_with("FAIL"));
    lines.push(if bad { "SHIP RED" } else { "SHIP OK" }.into());
    Ok((bad.into(), lines.join("\n")))
}
