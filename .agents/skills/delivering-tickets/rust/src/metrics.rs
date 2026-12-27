//! Read-only observations from ticket history. No extrapolation across missing events.
use crate::{config, read_json, state::items, Args, Output, Value};
use serde_json::json;
use std::{collections::BTreeMap, fs, path::Path};

fn measure(file: &Path) -> Result<Value, String> {
    let s = read_json(file)?.ok_or_else(|| format!("Missing {}", file.display()))?;
    let history = items(&s["transitions"]);
    let mut phases = BTreeMap::new();
    let time = |v: &Value| {
        v["at"]
            .as_str()
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
    };
    for pair in history.windows(2) {
        if pair[0]["to"] != pair[1]["from"] {
            continue;
        }
        if let (Some(name), Some(a), Some(b)) =
            (pair[0]["to"].as_str(), time(&pair[0]), time(&pair[1]))
        {
            if b >= a {
                *phases.entry(name).or_insert(0i64) += (b - a).num_seconds();
            }
        }
    }
    let v = read_json(&file.with_file_name("verification.json"))?.unwrap_or_default();
    let checks = items(&v["checks"]);
    let passed = checks.iter().filter(|r| r["status"] == "PASS").count();
    let total = checks
        .iter()
        .filter(|r| r["required"] != false && r["status"] != "N/A")
        .count();
    let fields = &s["deliveryMetrics"];
    Ok(json!({
        "key":s["key"],"phase":s["phase"],"mode":s["mode"],
        "phaseSeconds":phases,
        "observedSeconds":history.first().and_then(time).zip(history.last().and_then(time)).filter(|(a,b)|b>=a && history.len()>1).map(|(a,b)|(b-a).num_seconds()),
        "reopenedGates": history.iter().filter(|t|matches!(t["from"].as_str(),Some("g1"|"g2")) && matches!(t["to"].as_str(),Some("plan"|"respec")) || t["from"]=="g2" && t["to"]=="code").count(),
        "returnsToCode":history.iter().filter(|t|t["to"]=="code" && t["from"]!="g1").count(),
        "passed":passed,"applicable":total,"passRate":(total>0).then_some(passed as f64/total as f64),
        "tokens": fields["tokens"], "workers":fields["workers"], "unnecessaryDelegations":fields["unnecessaryDelegations"],
        "reviewFindings":fields["reviewFindings"],"fixRounds":fields["fixRounds"],"firstPass":fields["firstPass"]
    }))
}

pub fn run(cfg: &Value, a: &Args) -> Output {
    let root = Path::new(config::string(cfg, "/paths/state"));
    let files = match (a.get("key"), a.get("last")) {
        ("", n) => {
            let count = n
                .parse::<usize>()
                .ok()
                .filter(|x| *x > 0)
                .ok_or("Expected --last <positive count>")?;
            let mut files = vec![];
            if root.exists() {
                for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
                    let entry = entry.map_err(|e| e.to_string())?;
                    if !entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                        continue;
                    }
                    let file = entry.path().join("state.json");
                    if file.is_file() {
                        files.push((
                            file.metadata()
                                .and_then(|m| m.modified())
                                .map_err(|e| e.to_string())?,
                            file,
                        ));
                    }
                }
            }
            files.sort_unstable();
            files
                .into_iter()
                .rev()
                .take(count)
                .map(|(_, file)| file)
                .collect()
        }
        (key, "") => vec![root.join(key.to_lowercase()).join("state.json")],
        _ => return Err("Choose --key or --last".into()),
    };
    let rows = files
        .iter()
        .map(|f| measure(f))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((
        0,
        serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?,
    ))
}
