use crate::{
    scope::{directories, section},
    Value,
};
use regex::Regex;
use std::{fs, path::Path};

pub struct Documents {
    pub dir: String,
    pub spec: String,
    pub plan: Option<String>,
    pub report: Option<String>,
}
pub fn read(path: &str) -> Result<Option<String>, String> {
    if !Path::new(path).try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    fs::read_to_string(path)
        .map(Some)
        .map_err(|e| format!("{path}: {e}"))
}
impl Documents {
    pub fn load(cfg: &Value, key: &str) -> Result<Self, String> {
        let dir = directories(cfg, key)[0].clone();
        let spec_file = format!("{dir}{key}-spec.md");
        let spec = read(&spec_file)?
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Missing {spec_file}"))?;
        Ok(Self {
            spec,
            plan: read(&format!("{dir}{key}-plan.md"))?,
            report: read(&format!("{dir}{key}-report.md"))?,
            dir,
        })
    }
    pub fn owners(&self) -> Vec<(String, String)> {
        let id = Regex::new("^AC[0-9]+$").unwrap();
        table(&section(&self.spec, 2))
            .iter()
            .filter(|r| id.is_match(r.get("ac")))
            .map(|r| (r.get("ac").into(), r.get("owner").into()))
            .collect()
    }
    pub fn tests(&self) -> Vec<Row> {
        match self.plan.as_ref().filter(|p| !p.is_empty()) {
            Some(p) => table(&section(p, 2)),
            None => table(&section(&self.spec, 6)),
        }
    }
}
pub fn split(line: &str) -> Vec<String> {
    let mut parts = vec![];
    let mut current = String::new();
    for ch in line.trim().chars() {
        if ch == '|' && !current.ends_with('\\') {
            parts.push(current.trim().to_owned());
            current.clear()
        } else {
            current.push(ch)
        }
    }
    parts.into_iter().skip(1).collect()
}
pub struct Row(Vec<(String, String)>);
impl Row {
    pub fn get(&self, name: &str) -> &str {
        self.0
            .iter()
            .find(|(k, _)| {
                if name == "ac" {
                    k == name
                } else {
                    k.starts_with(name)
                }
            })
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    }
}
pub fn table(body: &str) -> Vec<Row> {
    let separator = Regex::new(r"^\|\s*:?-{3,}").unwrap();
    let mut rows = body
        .lines()
        .map(str::trim)
        .skip_while(|s| !s.starts_with('|'))
        .take_while(|s| s.starts_with('|'))
        .filter(|s| !separator.is_match(s))
        .map(split);
    let Some(headers) = rows.next() else {
        return vec![];
    };
    rows.map(|row| Row(headers.iter().map(|k| k.to_lowercase()).zip(row).collect()))
        .collect()
}
pub fn owner(value: &str, name: &str) -> bool {
    value
        .to_ascii_lowercase()
        .split('+')
        .any(|s| s.split('(').next().unwrap_or("").trim() == name)
}
pub fn deliverable(value: &str) -> bool {
    !value.trim().to_ascii_lowercase().starts_with("removed")
        && ["local", "display", "external"]
            .iter()
            .any(|k| owner(value, k))
}
pub fn filled(value: &str) -> bool {
    !matches!(value.trim(), "" | "—" | "–" | "-")
}
/// Whether `text` holds the test id `id` as a whole id: `TC-A-001` is not found in `TC-A-0010`.
pub fn has_id(text: &str, id: &str) -> bool {
    text.match_indices(id)
        .any(|(i, _)| !text[i + id.len()..].starts_with(|c: char| c.is_ascii_digit()))
}
pub fn expand(input: &str, ac: bool) -> Result<Vec<String>, String> {
    let (range, id) = if ac {
        (r"(AC)([0-9]+)\s*[-–]\s*AC([0-9]+)", r"AC[0-9]+")
    } else {
        (
            r"(TC-(?:[A-Z][A-Z0-9]*-)*)([0-9]+)\.\.([0-9]+)",
            r"TC-(?:[A-Z][A-Z0-9]*-)*[0-9]+",
        )
    };
    let range = Regex::new(range).unwrap();
    let mut ids = vec![];
    let mut seen = std::collections::HashSet::new();
    for m in range.captures_iter(input) {
        let num = |v: &str| v.parse::<u64>().map_err(|_| "Invalid ID range");
        let start = num(&m[2])?;
        let end = num(&m[3])?;
        let width = m[2].len();
        if end.saturating_sub(start) > 10000 || width > 64 {
            return Err("ID range too large".into());
        }
        for i in start..=end {
            let value = format!("{}{i:0width$}", &m[1]);
            if seen.insert(value.clone()) {
                ids.push(value)
            }
        }
    }
    let source = if ac {
        input.into()
    } else {
        range.replace_all(input, " ")
    };
    for m in Regex::new(id).unwrap().find_iter(&source) {
        let tail = &source[m.end()..];
        if !ac
            && (tail
                .strip_prefix('.')
                .is_some_and(|v| v.starts_with(|c: char| c == '.' || c.is_alphanumeric()))
                || tail
                    .strip_prefix('-')
                    .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit())))
        {
            continue;
        }
        if seen.insert(m.as_str().to_string()) {
            ids.push(m.as_str().to_string())
        }
    }
    Ok(ids)
}
pub fn by_ac(rows: &[Row]) -> Result<Vec<(String, &Row)>, String> {
    let mut result: Vec<(String, &Row)> = vec![];
    for row in rows {
        for id in expand(row.get("ac"), true)? {
            if let Some(pair) = result.iter_mut().find(|p| p.0 == id) {
                pair.1 = row
            } else {
                result.push((id, row))
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_whole_ids_and_ranges() {
        let ids = |s: &str| expand(s, false).unwrap().join(" ");
        assert_eq!(ids("TC-A-001..003: x"), "TC-A-001 TC-A-002 TC-A-003");
        assert_eq!(ids("TC-A-001, TC-A-001 and TC-B-2"), "TC-A-001 TC-B-2");
        // A date-like tail is another id, and the full stop of a sentence is not part of one.
        assert_eq!(ids("TC-A-001-2"), "");
        assert_eq!(ids("Covered by TC-A-001. TC-A-002."), "TC-A-001 TC-A-002");
        assert_eq!(ids("TC-A-001.spec.ts"), "");
    }
}
