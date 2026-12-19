//! Runs the project's typecheck once and splits its errors into ticket-caused (in a file the ticket changed) and
//! pre-existing (everywhere else). Red only on ticket-caused errors.
use crate::{config, shell, state::word, Args, Output, Value};
use regex::Regex;
use std::{sync::LazyLock, time::Duration};

// tsc `file(l,c): error TS…`; mypy / pyright `file:l[:c]: [- ]error: …`; go build / vet `file:l:c: <message>`.
static FORMATS: LazyLock<[Regex; 3]> = LazyLock::new(|| {
    [
        r"^(.+?)\(\d+,\d+\): error\b",
        r"(?i)^(.+?):\d+(?::\d+)?:?\s*(?:-\s*)?error\b",
        r"^(\S+\.go):\d+:\d+: (.*)",
    ]
    .map(|p| Regex::new(p).unwrap())
});

fn error_file(line: &str) -> Option<String> {
    let found = FORMATS.iter().find_map(|f| f.captures(line.trim()))?;
    let is_note =
        |m: regex::Match| m.as_str().starts_with("warning") || m.as_str().starts_with("note");
    if found.get(2).is_some_and(is_note) {
        return None;
    }
    Some(super::relative(&found[1]))
}

#[derive(Default)]
struct Errors<'a> {
    ticket: Vec<&'a str>,
    elsewhere: usize,
    unparsed: usize,
}
fn split<'a>(output: &'a str, changed: &[String]) -> Errors<'a> {
    let error = Regex::new(r"(?i)\berror\b").unwrap();
    let total = Regex::new(r"^Found \d+ errors?\b").unwrap();
    let mut errors = Errors::default();
    for line in output.lines() {
        match error_file(line) {
            Some(file) if changed.contains(&file) => errors.ticket.push(line.trim()),
            Some(_) => errors.elsewhere += 1,
            None if error.is_match(line) && !total.is_match(line.trim()) => errors.unparsed += 1,
            None => {}
        }
    }
    errors
}

pub fn run(cfg: &Value, a: &Args) -> Output {
    let own = word(&cfg["capabilities"]["scoped-typecheck"]["command"]);
    let command = [a.get("command"), own].into_iter().find(|c| !c.is_empty());
    let Some(command) = command.or_else(|| config::command(cfg, "typecheck")) else {
        return Ok((1, "TYPECHECK RED: no command (commands.typecheck)".into()));
    };
    let changed = super::files(cfg, &a.words, a.get("since"))?;
    let timeout = Duration::from_millis(config::integer(cfg, "/gate/timeoutMs"));
    let run =
        shell::capture(&shell::fill(command, &[])?, timeout, &[]).map_err(|e| e.to_string())?;
    let output = format!("{}{}", run.stdout, run.stderr);
    let errors = split(&output, &changed);
    let fail = |line: &&str| format!("FAIL typecheck: {line}");
    let mut lines: Vec<_> = errors.ticket.iter().map(fail).collect();
    // why: a failing command whose errors name no file (config error, crash) must not pass as "no ticket errors".
    let crashed = !run.ok && errors.ticket.is_empty() && errors.elsewhere == 0;
    if crashed {
        let all: Vec<_> = output.trim().lines().collect();
        lines.extend(all[all.len().saturating_sub(10)..].iter().map(fail));
        if run.timed_out {
            lines.push("FAIL typecheck: the command timed out (gate.timeoutMs)".into())
        }
    }
    let unparsed = match errors.unparsed {
        0 => String::new(),
        n => format!(" · {n} unparsed"),
    };
    let red = crashed || !errors.ticket.is_empty();
    lines.push(format!(
        "TYPECHECK {} ({} in changed files · {} pre-existing elsewhere{unparsed})",
        if red { "RED" } else { "OK" },
        errors.ticket.len(),
        errors.elsewhere
    ));
    Ok((red.into(), lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tsc_mypy_pyright_and_go_lines_name_their_file() {
        let here = std::env::current_dir().unwrap().join("src").join("lib.rs");
        let absolute = format!("  {}:3:7 - error: nope", here.display());
        for (line, file) in [
            (
                "src/app/(group)/a.ts(3,5): error TS2322: bad",
                Some("src/app/(group)/a.ts"),
            ),
            ("app/m.py:4: error: Incompatible types", Some("app/m.py")),
            (&absolute, Some("src/lib.rs")),
            ("./pkg/a.go:12:3: undefined: x", Some("pkg/a.go")),
            ("pkg/a.go:12:3: warning: shadow", None),
            ("app/m.py:4: note: see here", None),
            ("Found 3 errors in 2 files.", None),
        ] {
            assert_eq!(error_file(line).as_deref(), file, "{line}");
        }
    }

    #[test]
    fn errors_are_split_by_the_files_of_the_ticket() {
        let output = "src/a.ts(1,1): error TS1: a\r\nsrc/old.ts(2,2): error TS2: b\nerror: something went wrong\nFound 2 errors in 2 files.\nall good";
        let e = split(output, &["src/a.ts".into()]);
        assert_eq!(
            (e.ticket, e.elsewhere, e.unparsed),
            (vec!["src/a.ts(1,1): error TS1: a"], 1, 1)
        );
    }
}
