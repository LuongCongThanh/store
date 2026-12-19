use crate::{
    config,
    docs::{read, split},
    scope::directories,
    Args, Output, Value,
};
use regex::Regex;
use std::fs;

fn escape(s: &str) -> String {
    let mut value = String::new();
    for c in s.replace("\r\n", " ").replace('\n', " ").trim().chars() {
        if c == '|' && !value.ends_with('\\') {
            value.push('\\')
        }
        value.push(c)
    }
    value
}
fn edit(spec: &str, a: &Args, setting: bool) -> Result<String, String> {
    let mut lines: Vec<_> = spec.split('\n').map(String::from).collect();
    let added = a.get("add").trim();
    if !setting && !(added.starts_with('|') && added.ends_with('|') && added.len() > 1) {
        return Err("--add needs a full table row: \"| Q9 | … |\"".into());
    }
    let start = Regex::new(r"^## 5\.(\s|$)").unwrap();
    let heading = Regex::new(r"^## [0-9]+\.").unwrap();
    let i = lines
        .iter()
        .position(|l| start.is_match(l))
        .ok_or("spec has no \"## 5.\" section")?
        + 1;
    let end = (i..lines.len())
        .find(|&n| heading.is_match(&lines[n]))
        .unwrap_or(lines.len());
    let mut table = (i..end).filter(|&n| lines[n].trim_start().starts_with('|'));
    let header = table.next().ok_or("section 5 has no table")?;
    if setting {
        let names = split(&lines[header]);
        let col = |kind: &str| {
            names
                .iter()
                .position(|k| k.to_lowercase().starts_with(kind))
                .ok_or("section 5 table needs Decision and Source columns")
        };
        let decision = col("decision")?;
        let source = col("source")?;
        let q = a.get("q");
        let target = table
            .find(|&n| split(&lines[n]).first().is_some_and(|id| id == q))
            .ok_or_else(|| format!("no row {q} in section 5"))?;
        let mut cells = split(&lines[target]);
        cells.resize(cells.len().max(names.len()), String::new());
        cells[decision] = escape(a.get("decision"));
        cells[source] = escape(a.get("source"));
        lines[target] = format!("| {} |", cells.join(" | "));
    } else {
        let id = split(added).into_iter().next().unwrap_or_default();
        let mut last = header;
        for n in std::iter::once(header).chain(table) {
            if split(&lines[n]).first() == Some(&id) {
                return Err(format!("row {id} already exists"));
            }
            last = n;
        }
        lines.insert(last + 1, added.into());
    }
    Ok(lines.join("\n"))
}
pub fn run(cfg: &Value, key: &str, a: &Args) -> Output {
    let file = format!("{}{key}-spec.md", directories(cfg, key)[0]);
    let spec = read(&file)?
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Missing {file}"))?;
    let setting = !a.get("q").is_empty() && a.has("decision") && !a.get("source").is_empty();
    let updated = match edit(&spec, a, setting) {
        Ok(u) => u,
        Err(e) => return Ok((1, format!("DECISION RED: {e}"))),
    };
    let size = updated.chars().count() as u64;
    let limit = config::integer(cfg, "/docLimits/spec");
    fs::write(file, updated).map_err(|e| e.to_string())?;
    Ok((
        0,
        format!(
            "DECISION OK {} · spec {size} chars / {limit} chars{}",
            if setting { a.get("q") } else { "row added" },
            if size > limit { " (OVER LIMIT)" } else { "" }
        ),
    ))
}
