//! Dependency-direction rules from `capabilities.boundaries.rules`, checked on the import specifiers of changed files.
//! Named groups captured by `from` are substituted into `forbid` as `$<name>`, escaped, so one rule can say
//! "a feature imports no other feature": from `^src/features/(?<f>[^/]+)/`, forbid `^@features/(?!$<f>/)`.
use crate::{
    config::{escape, pattern},
    imports::{imports, is_source},
    state::items,
    Args, Output, Value,
};
use regex::{Captures, Regex};
use std::{fs, path::Path};

fn strings(v: &Value) -> impl Iterator<Item = &str> {
    items(v).iter().filter_map(Value::as_str)
}
fn label(rule: &Value, index: usize) -> String {
    rule["name"]
        .as_str()
        .map_or_else(|| format!("rules[{index}]"), String::from)
}
fn group() -> Regex {
    Regex::new(r"\$<(\w+)>").unwrap()
}

fn rule_problems(rules: &[Value]) -> Vec<String> {
    let mut problems = vec![];
    for (i, rule) in rules.iter().enumerate() {
        let label = label(rule, i);
        if !rule["from"].is_string() || items(&rule["forbid"]).is_empty() {
            problems.push(format!(
                r#"{label}: needs "from" and a non-empty "forbid" list"#
            ));
        }
        for source in rule["from"]
            .as_str()
            .into_iter()
            .chain(strings(&rule["forbid"]))
            .chain(strings(&rule["except"]))
        {
            if let Err(e) = pattern(&group().replace_all(source, "x")) {
                problems.push(format!("{label}: bad regex {source}: {e}"))
            }
        }
    }
    problems
}
fn check(file: &str, source: &str, rules: &[Value]) -> Result<Vec<String>, String> {
    let mut problems = vec![];
    let imports = imports(file, source);
    for (i, rule) in rules.iter().enumerate() {
        let from = pattern(rule["from"].as_str().unwrap_or(""))?;
        let Some(found) = from.find(file) else {
            continue;
        };
        let mut excepted = false;
        for except in strings(&rule["except"]) {
            excepted |= pattern(except)?.find(file).is_some()
        }
        if excepted {
            continue;
        }
        let forbid = strings(&rule["forbid"])
            .map(|source| {
                pattern(&group().replace_all(source, |c: &Captures| {
                    escape(found.named_group(&c[1]).map_or("", |range| &file[range]))
                }))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for import in &imports {
            if forbid.iter().any(|p| p.find(&import.value).is_some()) {
                problems.push(format!(
                    "{file}:{}: {}: must not import {}",
                    import.line,
                    label(rule, i),
                    import.value
                ))
            }
        }
    }
    Ok(problems)
}

pub fn run(cfg: &Value, a: &Args) -> Output {
    let rules = items(&cfg["capabilities"]["boundaries"]["rules"]);
    if rules.is_empty() {
        return Ok((1, "BOUNDARIES RED: no capabilities.boundaries.rules; add rules or set capabilities.boundaries.check to the project tool".into()));
    }
    let bad = rule_problems(rules);
    if !bad.is_empty() {
        let mut lines: Vec<_> = bad.iter().map(|p| format!("FAIL rule: {p}")).collect();
        lines.push("BOUNDARIES RED".into());
        return Ok((1, lines.join("\n")));
    }
    let mut lines = vec![];
    let mut count = 0;
    for file in super::files(cfg, &a.words, a.get("since"))? {
        if is_source(&file) && Path::new(&file).is_file() {
            count += 1;
            let bytes = fs::read(&file).map_err(|e| format!("{file}: {e}"))?;
            let problems = check(&file, &String::from_utf8_lossy(&bytes), rules)?;
            lines.extend(problems.iter().map(|p| format!("FAIL boundaries: {p}")));
        }
    }
    let red = !lines.is_empty();
    lines.push(if red {
        "BOUNDARIES RED".into()
    } else {
        format!("BOUNDARIES OK ({count} files · {} rules)", rules.len())
    });
    Ok((red.into(), lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_captured_name_is_matched_literally() {
        let rules = [json!({"name":"r","from":"^src/(?<f>[^/]+)/","forbid":["^@/(?!$<f>/)"]})];
        let source = "import a from '@/a.b/x';\nimport b from '@/aXb/x';\n";
        assert_eq!(
            check("src/a.b/c.ts", source, &rules).unwrap(),
            ["src/a.b/c.ts:2: r: must not import @/aXb/x"]
        );
        assert!(check("lib/c.ts", source, &rules).unwrap().is_empty());
    }
}
