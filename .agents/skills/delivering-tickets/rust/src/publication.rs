//! Local, revision-bound provider observations. Never create a commit to record CI.
use crate::{config, project, read_json, scope::git, state::word, workflow, Args, Output, Value};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn path(key: &str) -> Result<PathBuf, String> {
    let common = git(&["rev-parse", "--git-common-dir"])?;
    let name = Sha256::digest(key.to_lowercase().as_bytes());
    Ok(Path::new(common.trim_end())
        .join("dt-publication")
        .join(format!("{name:x}.json")))
}

pub fn load(key: &str) -> Result<Option<Value>, String> {
    read_json(&path(key)?)
}

fn oid(reference: &str) -> Result<String, String> {
    Ok(
        git(&["rev-parse", "--verify", "--end-of-options", reference])?
            .trim()
            .into(),
    )
}

fn green(v: &Value) -> bool {
    let Some(expected) = v["expected"].as_array() else {
        return false;
    };
    let Some(checks) = v["checks"].as_object() else {
        return false;
    };
    !expected.is_empty()
        && expected.iter().all(|name| {
            let name = word(name);
            !name.trim().is_empty() && checks.get(name).is_some_and(|c| c == "pass")
        })
        && checks.values().all(|c| c == "pass")
        && v["policies"] == true
        && v["mergeable"] == true
}

pub fn run(cfg: &Value, s: &Value, key: &str, a: &Args) -> Output {
    if !matches!(word(&s["phase"]), "publish" | "done") {
        return Err("publication requires publish or legacy done".into());
    }
    let Some(file) = a.all("snapshot").last() else {
        return Ok((
            0,
            load(key)?.map_or_else(
                || "PUBLICATION unknown".into(),
                |v| format!("PUBLICATION cached {v}"),
            ),
        ));
    };
    let input = read_json(Path::new(file))?.ok_or("missing provider snapshot")?;
    let status = word(&input["status"]);
    match crate::state::delivery_target(s)? {
        "pr" => (),
        "push" if status == "pushed" => (),
        target => return Err(format!("deliveryTarget {target} excludes {status}")),
    }
    let branch = word(&s["branch"]);
    let target = config::string(cfg, "/git/baseBranch");
    let head = word(&input["head"]);
    let base = word(&input["base"]);
    let pr = input["pr"].as_u64().unwrap_or(0);
    if !matches!(
        status,
        "pushed" | "pr-open" | "ci-running" | "ci-failed" | "ready-to-merge" | "merged"
    ) {
        return Err("unknown publication status".into());
    }
    if branch.is_empty()
        || branch == target
        || input["branch"] != branch
        || input["target"] != target
        || !matches!(head.len(), 40 | 64)
        || !head.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("wrong branch, target or head".into());
    }
    if status == "pushed" && pr != 0 {
        return Err("use pr-open when the PR number is known".into());
    }
    if status != "pushed" && pr == 0 {
        return Err("missing PR number".into());
    }
    // A merged source branch may already be gone. Only accept an observed merge for a known revision.
    let path = path(key)?;
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))
        .map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|e| format!("publication lock: {e}"))?;
    let old = read_json(&path)?.unwrap_or_default();
    let same_pr = old["pr"] == pr && old["branch"] == branch && old["target"] == target;
    let same_head = same_pr && old["head"] == head;
    if status == "merged" {
        if !same_head || input["merged"] != true {
            return Err("need provider confirmation for the recorded PR head".into());
        }
    } else {
        if oid("HEAD")? != head
            || git(&["branch", "--show-current"])?.trim() != branch
            || oid(&format!("refs/remotes/origin/{branch}"))? != head
        {
            return Err(
                "refresh origin: PR head must match the checked-out ticket and origin".into(),
            );
        }
        if status != "pushed" && oid(&format!("refs/remotes/origin/{target}"))? != base {
            return Err("refresh origin: stale target revision".into());
        }
    }
    if old["status"] == "merged" && same_pr && status != "merged" {
        return Err("PR already merged".into());
    }
    if status == "pushed" && old["pr"].as_u64().unwrap_or(0) > 0 && old["head"] == head {
        return Err("PR already recorded for this head: refresh its status".into());
    }
    if status == "ready-to-merge" && !green(&input) {
        return Err("incomplete CI, policies or mergeability".into());
    }
    // Preserve only bounded provider identifiers, never the raw snapshot or logs.
    let mut evidence = json!({});
    for field in ["provider", "repository", "observedAt"] {
        if let Some(v) = input.get(field) {
            let value = v
                .as_str()
                .filter(|x| {
                    !x.trim().is_empty() && x.len() <= 256 && !x.chars().any(char::is_control)
                })
                .ok_or_else(|| format!("invalid {field}"))?;
            if field == "observedAt" {
                chrono::DateTime::parse_from_rfc3339(value).map_err(|_| "invalid observedAt")?;
            }
            evidence[field] = v.clone();
        }
    }
    if let Some(runs) = input.get("runs") {
        let mut ids = Vec::new();
        for run in runs.as_array().ok_or("invalid runs")? {
            let id = word(&run["id"]);
            let name = word(&run["name"]);
            if id.is_empty()
                || id.len() > 128
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                || name.trim().is_empty()
                || name.len() > 256
                || name.chars().any(char::is_control)
                || !run["status"].is_string()
                || input["checks"][name] != run["status"]
            {
                return Err("run must identify a matching check and status".into());
            }
            ids.push(json!({"id":id,"name":name}));
        }
        if status == "ready-to-merge"
            && input["checks"]
                .as_object()
                .unwrap()
                .keys()
                .any(|name| !ids.iter().any(|row| row["name"] == *name))
        {
            return Err("missing run evidence for a check".into());
        }
        evidence["runs"] = json!(ids);
    }
    if crate::state::SECRETS.is_match(&evidence.to_string()) {
        return Err("remove credentials from provider evidence".into());
    }
    let mut hold = old["heldPr"] == pr && pr != 0;
    let mut held_pr = old["heldPr"].as_u64().unwrap_or(0);
    if a.has("decision") {
        if status != "ready-to-merge" {
            return Err("record a decision only for a verified revision".into());
        }
        hold = match a.get("decision") {
            "hold" => {
                held_pr = pr;
                true
            }
            "resume" => {
                held_pr = 0;
                false
            }
            _ => return Err("decision must be hold or resume".into()),
        };
    }
    let mut record = json!({"status":status,"branch":branch,"target":target,"head":head,
        "base":if status=="pushed" || status=="merged"{""}else{base},"pr":pr,"hold":hold,"heldPr":held_pr,"at":workflow::now()});
    if evidence != json!({}) {
        record["evidence"] = evidence;
    }
    project::atomic(&path, &record)?;
    Ok((0, format!("PUBLICATION {record}")))
}
