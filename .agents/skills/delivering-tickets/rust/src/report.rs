use crate::{
    config,
    docs::*,
    scope::{directories, section},
    state::{items, text},
    Output, Value,
};
use chrono::DateTime;
use regex::Regex;
use std::{fs, time::SystemTime};

fn quality(report: &str, limit: u64, out: &mut Vec<String>) {
    let lines: Vec<_> = report.lines().collect();
    for i in 1..=7 {
        if !lines.iter().any(|l| {
            l.strip_prefix(&format!("## {i}."))
                .is_some_and(|s| s.is_empty() || s.starts_with(char::is_whitespace))
        }) {
            out.push(format!("section {i} is missing"))
        }
    }
    let size = report.chars().count();
    if limit > 0 && size as u64 > limit {
        out.push(format!(
            "report is {size} chars, over the cap of {limit} chars"
        ))
    }
    let mut fence = false;
    let inline = Regex::new(r"`[^`]*`").unwrap();
    let placeholder = Regex::new(r"<[A-Za-z][^<>\n|]{0,60}>").unwrap();
    let ignore = Regex::new(r"^<(br\s*/?>|https?:)").unwrap();
    for (i, l) in lines.iter().enumerate() {
        if l.trim_start().starts_with("```") {
            fence = !fence
        }
        if fence {
            continue;
        }
        for m in placeholder.find_iter(&inline.replace_all(l, "")) {
            if !ignore.is_match(m.as_str()) {
                out.push(format!(
                    "line {}: template placeholder {}",
                    i + 1,
                    m.as_str()
                ))
            }
        }
    }
    let heading = Regex::new(r"^(#{2,3}) (.+)$").unwrap();
    for (i, line) in lines.iter().enumerate() {
        if let Some(h) = heading.captures(line) {
            let next = lines[i + 1..].iter().find(|l| !l.trim().is_empty());
            if next.is_none_or(|l| {
                heading
                    .captures(l)
                    .is_some_and(|n| n[1].len() <= h[1].len())
            }) {
                out.push(format!("section \"{}\" is empty", &h[2]))
            }
        }
    }
    let results = Regex::new(r"(?i)^\| *results *\|").unwrap();
    let raw = lines
        .iter()
        .take_while(|l| !l.starts_with("## 1."))
        .find(|l| results.is_match(l));
    let cells = raw.map(|s| split(s)).unwrap_or_default();
    let cell = cells.get(1).map_or("", String::as_str);
    if !Regex::new(r"[0-9]+ */ *[0-9]+").unwrap().is_match(cell)
        || Regex::new("<[^>]+>").unwrap().is_match(cell)
    {
        out.push("header \"Results\" needs final test counts (n/n)".into())
    }
}
/// Rows of section 4's *How it ran* table; each names what the review covered.
const REVIEW_ROWS: [&str; 7] = [
    "Base",
    "Diffs",
    "Mode",
    "Standards sources",
    "Spec inputs",
    "Mechanical checks",
    "Rounds",
];
/// When the ticket last went back to implementation: a review log older than that is stale.
fn last_code_entry(s: &Value) -> Option<SystemTime> {
    items(&s["transitions"])
        .iter()
        .rev()
        .find(|t| t["to"] == "code")
        .and_then(|t| DateTime::parse_from_rfc3339(t["at"].as_str()?).ok())
        .map(SystemTime::from)
}
/// A ticket with slices changed code: it ships only with fresh reports of both review axes and
/// a section 4 that says how the review ran and lists its review gaps. From G2 on, a gap that
/// touches an AC, behavior or safety needs the user's decision.
fn code_review(section: &str, s: &Value, state_dir: &str, out: &mut Vec<String>) {
    if items(&s["slices"]).is_empty() {
        return;
    }
    let since = last_code_entry(s);
    for axis in ["standards", "spec"] {
        let log = format!("{state_dir}logs/review-{axis}.md");
        match fs::metadata(&log).and_then(|m| m.modified()) {
            Err(_) => out.push(format!("section 4: {log} is missing (phase 5 step 3)")),
            Ok(at) if since.is_some_and(|code| at < code) => out.push(format!(
                "section 4: {log} predates the last return to code; review again (phase 5 step 3)"
            )),
            Ok(_) => {}
        }
    }
    let rows: Vec<Vec<String>> = section
        .lines()
        .filter(|l| l.starts_with('|'))
        .map(split)
        .collect();
    for name in REVIEW_ROWS {
        if !rows
            .iter()
            .any(|c| c.first().is_some_and(|f| f == name) && c.get(1).is_some_and(|v| filled(v)))
        {
            out.push(format!("section 4: \"How it ran\" needs its {name} row"))
        }
    }
    let Some(gaps) = section.split("\n### 4.6").nth(1) else {
        out.push("section 4: subsection 4.6 Review gaps is missing".into());
        return;
    };
    if !matches!(text(&s["phase"]), "g2" | "ship" | "publish" | "done") {
        return;
    }
    let gaps = gaps.split("\n### ").next().unwrap_or("");
    for cells in gaps
        .lines()
        .filter(|l| l.starts_with('|'))
        .map(split)
        .skip(2)
    {
        let cell = |i: usize| cells.get(i).map_or("", String::as_str);
        let none = !filled(cell(2)) || cell(2).eq_ignore_ascii_case("none");
        let decision = cell(4);
        if !none && (!filled(decision) || decision.to_lowercase().starts_with("not asked")) {
            out.push(format!(
                "section 4.6: gap {} touches {} and needs the user's decision (ask it at G2)",
                cell(0),
                cell(2)
            ))
        }
    }
}
pub fn run(cfg: &Value, s: &Value, key: &str) -> Output {
    let file = format!("{}{key}-report.md", directories(cfg, key)[0]);
    let report = read(&file)?
        .filter(|r| !r.is_empty())
        .ok_or_else(|| format!("Missing {file}"))?;
    let docs = Documents::load(cfg, key)?;
    let mut out = vec![];
    quality(&report, config::integer(cfg, "/docLimits/report"), &mut out);
    let rows = table(&section(&report, 2));
    let by_id = by_ac(&rows)?;
    let blockers: Vec<_> = items(&s["blocked"])
        .iter()
        .filter_map(|i| i["ac"].as_str())
        .collect();
    let pass = Regex::new(r"(?i)✅|\bPASS\b").unwrap();
    let blocked = Regex::new(r"(?i)⏸|\bblocked\b").unwrap();
    let fail = Regex::new(r"(?i)❌|\bFAIL").unwrap();
    for (id, owner) in docs.owners() {
        if !deliverable(&owner) {
            continue;
        }
        let Some((_, r)) = by_id.iter().find(|(k, _)| k == &id) else {
            out.push(format!("{id}: no row in section 2"));
            continue;
        };
        let result = r.get("result");
        if !pass.is_match(result) && !blocked.is_match(result) && !fail.is_match(result) {
            out.push(format!("{id}: result must be ✅ / ❌ / ⏸"))
        }
        if pass.is_match(result) && !filled(r.get("evidence")) {
            out.push(format!("{id}: a passing AC needs its evidence path"))
        }
        if blocked.is_match(result) && !blockers.contains(&id.as_str()) {
            out.push(format!(
                "{id}: marked blocked but state.blocked has no item for it"
            ))
        }
    }
    let requests = section(&report, 3);
    for id in blockers {
        if !requests.contains(id) {
            out.push(format!("{id}: blocker needs its request in section 3"))
        }
    }
    code_review(&section(&report, 4), s, &directories(cfg, key)[1], &mut out);
    let mut fence = false;
    if !section(&report, 7).lines().any(|l| {
        if l.trim_start().starts_with("```") {
            fence = !fence;
            false
        } else {
            fence && !l.trim().is_empty()
        }
    }) {
        out.push("section 7 needs the re-run commands in a code block".into())
    }
    if out.is_empty() {
        Ok((0, format!("REPORT OK ({} chars)", report.chars().count())))
    } else {
        Ok(crate::red("report", out, "REPORT RED"))
    }
}
