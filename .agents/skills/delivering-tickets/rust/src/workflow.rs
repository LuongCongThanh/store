use crate::{
    agent, read_line, red, skill_root,
    state::{self, items, present, text, PHASES},
    Args, Output, Ticket,
};
use chrono::{SecondsFormat, Utc};
use serde_json::{json, Value};

pub fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn field_mut<'a>(obj: &'a mut Value, key: &str) -> Result<&'a mut Value, String> {
    if let Value::Array(array) = obj {
        let i = if key.bytes().all(|b| b.is_ascii_digit()) {
            key.parse()
                .map_err(|_| format!("invalid array index {key}"))?
        } else {
            array
                .iter()
                .position(|x| x["id"] == key || x["ac"] == key)
                .ok_or_else(|| format!("no array item with id or ac {key}"))?
        };
        if i == array.len() {
            array.push(Value::Null)
        }
        return array
            .get_mut(i)
            .ok_or_else(|| format!("invalid array index {key}"));
    }
    Ok(obj
        .as_object_mut()
        .ok_or("expected an object")?
        .entry(key)
        .or_insert(Value::Null))
}

fn apply(state: &mut Value, op: &str, raw: &str) -> Result<String, String> {
    let (field, value) = raw
        .split_once('=')
        .filter(|(f, _)| !f.is_empty())
        .ok_or_else(|| format!("bad --{op} {raw}: expected <field.path>=<value>"))?;
    // why: `slices[0].status` would write a literal key `slices[0]` and leave the slice unchanged.
    if field.contains(['[', ']']) {
        return Err(format!(
            "{field}: use slices.0 or slices.<id>, not slices[0]"
        ));
    }
    let value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.into()));
    let first = field.split('.').next().unwrap();
    let owner = match first {
        "phase" => Some("transition-state --to"),
        "gates" => Some("transition-state --gate (or --restore-gate here)"),
        "shipStart" | "shipBase" | "lastTransition" | "transitions" => Some("transition-state"),
        "sessions" => Some("start-run"),
        _ => None,
    };
    if let Some(writer) = owner {
        return Err(format!("{first} is written by {writer}"));
    }
    let mut target = state;
    let mut parts = field.split('.').peekable();
    while let Some(segment) = parts.next() {
        target = field_mut(target, segment)?;
        if parts.peek().is_some() {
            if target.is_null() {
                *target = json!({})
            }
            if !target.is_array() && !target.is_object() {
                return Err(format!("{field}: {segment} is not an object or array"));
            }
        }
    }
    if op == "set" {
        *target = value
    } else {
        if target.is_null() {
            *target = json!([])
        }
        target
            .as_array_mut()
            .ok_or_else(|| format!("{field} is not an array"))?
            .push(value)
    }
    Ok(format!("{op} {field}"))
}
fn restore(s: &mut Value, a: &Args) -> Result<String, String> {
    let raw = a.get("restore-gate");
    let (gate, date) = raw.split_once('=').unwrap_or((raw, "undefined"));
    if !matches!(gate, "g1" | "g2") {
        return Err(format!("--restore-gate: gate must be g1 or g2, got {gate}"));
    }
    if date.len() != 10 || !state::date_prefix(date) {
        return Err(format!(
            "--restore-gate: date must be YYYY-MM-DD, got {date}"
        ));
    }
    let evidence = a.get("evidence");
    if evidence.is_empty() {
        return Err("--restore-gate needs --evidence \"<where the approval is recorded>\"".into());
    }
    for field in ["gates", "notes"] {
        if !s[field].is_null() && !s[field].is_object() {
            return Err(format!("{field} must be an object"));
        }
    }
    s["gates"][gate] = json!(date);
    s["notes"][format!("{gate}Restored")] = json!(format!("{date}: {evidence}"));
    Ok(format!("restore gates.{gate}"))
}
pub fn set(t: &mut Ticket, a: &Args, cfg: &Value, real_api: bool) -> Output {
    let s = &mut t.data;
    let check = |s: &Value| {
        let mut problems = state::problems(s, "", real_api);
        problems.extend(state::retro_file(s, cfg));
        problems
    };
    let green = check(s).is_empty();
    let mut done = vec![];
    for op in ["set", "push"] {
        for raw in a.all(op) {
            match apply(s, op, raw) {
                Ok(line) => done.push(line),
                Err(e) => return Ok((1, format!("SET RED: {e}"))),
            }
        }
    }
    if !a.get("restore-gate").is_empty() {
        match restore(s, a) {
            Ok(line) => done.push(line),
            Err(e) => return Ok((1, format!("SET RED: {e}"))),
        }
    }
    state::validate_shape(s)?;
    let problems = check(s);
    if green && !problems.is_empty() {
        return Ok(red(
            "state",
            problems,
            "SET RED: refused, the write would break the state contract",
        ));
    }
    t.save()?;
    Ok((0, format!("SET OK {}", done.join(", "))))
}

pub fn phase_file(phase: &str, bug: bool) -> Option<&'static str> {
    Some(match phase {
        "spec" if bug => "phases/1-bug.md",
        "spec" => "phases/1-spec.md",
        "plan" | "g1" => "phases/2-plan.md",
        "code" => "phases/3-code.md",
        "test-real" => "capabilities/real-api/PHASE.md",
        "verify" => "phases/4-verify.md",
        "review" | "g2" => "phases/5-review.md",
        "ship" => "phases/6-ship.md",
        "publish" | "done" => "phases/7-publish.md",
        "respec" => "phases/respec.md",
        _ => return None,
    })
}

fn allowed(from: &str, to: &str) -> bool {
    let targets: &[&str] = match from {
        "spec" => &["plan", "blocked", "respec"],
        "plan" => &["g1", "blocked", "respec"],
        "g1" => &["plan", "code", "blocked", "respec"],
        "code" => &["test-real", "verify", "blocked", "respec"],
        "test-real" => &["code", "verify", "blocked", "respec"],
        "verify" => &["code", "review", "blocked", "respec"],
        "review" => &["code", "g2", "blocked", "respec"],
        "g2" => &["code", "ship", "respec"],
        "ship" => &["code", "publish", "done", "respec"],
        "publish" | "done" => &["respec"],
        "respec" => &[
            "plan",
            "g1",
            "code",
            "test-real",
            "verify",
            "review",
            "blocked",
            "ship",
            "publish",
            "done",
        ],
        "blocked" => &[
            "blocked",
            "spec",
            "plan",
            "code",
            "test-real",
            "verify",
            "review",
            "respec",
        ],
        _ => &[],
    };
    targets.contains(&to)
}
fn guards(s: &Value, to: &str, real_api: bool, resolve: &str, repair: bool) -> Vec<String> {
    let from = text(&s["phase"]);
    let mut p = vec![];
    if !PHASES.contains(&from) {
        p.push(format!(
            "unknown source phase {}",
            s.get("phase").map_or("undefined".into(), Value::to_string)
        ))
    }
    if !PHASES.contains(&to) {
        p.push(format!("unknown target phase {}", json!(to)))
    }
    if !p.is_empty() {
        return p;
    }
    let commits = items(&s["commits"]);
    let slices = items(&s["slices"]);
    let wip = to == "review"
        && matches!(from, "test-real" | "verify" | "blocked")
        && commits
            .iter()
            .any(|c| text(&c["note"]).to_ascii_lowercase().contains("wip"));
    if to == "ship" && state::delivery_target(s).is_ok_and(|target| target == "review") {
        p.push("deliveryTarget review stops at G2".into());
    }
    if let Err(error) = state::delivery_target(s) {
        p.push(error);
    }
    let bug = from == "g1" && to == "g2" && s["type"] == "bug" && slices.is_empty();
    if from == "g1" && to == "code" && s["type"] == "bug" && slices.is_empty() {
        p.push("bug without slices requires short G2".into());
    }
    if !allowed(from, to) && !wip && !bug && !repair {
        p.push(format!("transition {from} -> {to} is not allowed"))
    }
    if to == "test-real" && !real_api {
        p.push("test-real needs the real-api capability".into())
    }
    if from == "code" && to == "verify" && real_api {
        p.push("code -> verify skips test-real while real-api is on".into())
    }
    if (bug || from == "g1" && to == "code") && !present(&s["gates"]["g1"]) {
        p.push(format!("g1 -> {to} requires gates.g1"))
    }
    if from == "g2" && to == "ship" && !present(&s["gates"]["g2"]) {
        p.push("g2 -> ship requires gates.g2".into())
    }
    if from == "code"
        && matches!(to, "test-real" | "verify")
        && slices.iter().any(|x| x["status"] != "done")
    {
        p.push(format!("code -> {to} requires every slice to be done"))
    }
    let fresh = commits.len() as u64 > s["shipStart"].as_u64().unwrap_or(0);
    if from == "ship" && matches!(to, "publish" | "done") {
        if !fresh {
            p.push(format!("ship -> {to} requires a ticket commit"))
        }
        if to == "done" && s["shipStart"].is_number() {
            p.push("use publish before checking PR and CI".into())
        }
    }
    if from == "respec" && matches!(to, "publish" | "done" | "ship") {
        let delivered = matches!(to, "publish" | "done") && s["respecFrom"] == "ship" && fresh;
        if s["respecFrom"] != to && !delivered {
            p.push(format!("respec -> {to} requires respecFrom {to}"))
        }
        if to == "ship" && fresh {
            p.push("respec -> ship requires no ticket commit yet".into())
        }
        let delta = &s["delta"];
        if !delta.is_null()
            && (!delta.is_object()
                || ["acs", "files", "tests", "tcs"].iter().any(|&field| {
                    delta
                        .get(field)
                        .is_some_and(|v| v.as_array().is_none_or(|rows| !rows.is_empty()))
                }))
        {
            p.push(format!("respec -> {to} requires an empty delta"))
        }
        if to == "ship" && !present(&s["gates"]["g2"]) {
            p.push("respec -> ship requires gates.g2".into())
        }
    }
    let blockers = items(&s["blocked"]);
    let waiting = blockers
        .iter()
        .any(|x| x["decision"] != "continue" && (resolve.is_empty() || x["ac"] != resolve));
    if from == "blocked" && !matches!(to, "blocked" | "respec") && !wip {
        if !blockers.iter().any(|x| x["resumePhase"] == to) {
            p.push(format!(
                "blocked -> {to} requires a blocker with resumePhase {to}"
            ))
        } else if waiting {
            p.push(
                if resolve.is_empty() {
                    "resolve wait blockers with --resolve-blocker before resuming"
                } else {
                    "other blockers remain; target must stay blocked"
                }
                .into(),
            )
        }
    }
    if !resolve.is_empty() {
        if from != "blocked" {
            p.push("--resolve-blocker is valid only from blocked".into())
        }
        match blockers.iter().find(|x| x["ac"] == resolve) {
            None => p.push(format!("no blocker found for {resolve}")),
            Some(b) if !waiting && b["resumePhase"] != to => p.push(format!(
                "{resolve} resumes {}, not {to}",
                text(&b["resumePhase"])
            )),
            _ => {}
        }
    }
    p
}
/// Whether `label` is a slice, before its checks take their time.
pub fn known_slice(s: &Value, label: &str, handoff: &str) -> Result<(), String> {
    if handoff.trim().lines().count() > 5 {
        return Err("--handoff holds at most 5 lines: only what later slices reuse".into());
    }
    let known = items(&s["slices"]).iter().any(|x| x["id"] == label);
    known
        .then_some(())
        .ok_or_else(|| format!("--handoff needs the id of a slice as --label, got {label}"))
}
/// Closes the slice whose checks are green, and names the slices that can start.
pub fn finish_slice(t: &mut Ticket, a: &Args, key: &str) -> Result<String, String> {
    let id = a.get("label");
    let slices = t.data["slices"].as_array_mut();
    let slice = slices.and_then(|all| all.iter_mut().find(|x| x["id"] == id));
    let slice = slice.ok_or_else(|| format!("no slice {id} any more"))?;
    slice["status"] = json!("done");
    slice["handoff"] = json!(a.get("handoff"));
    let slices = items(&t.data["slices"]);
    let done = |id: &Value| {
        slices
            .iter()
            .any(|x| x["id"] == *id && x["status"] == "done")
    };
    let ready: Vec<_> = slices
        .iter()
        .filter(|x| x["status"] == "todo" && items(&x["dependsOn"]).iter().all(done))
        .map(|x| text(&x["id"]).to_string())
        .collect();
    let next: String = match ready[..] {
        [] if slices.iter().all(|x| x["status"] == "done") => "run the final check".into(),
        [] => "wait for the open slices".into(),
        _ => format!("ready: {}", ready.join(", ")),
    };
    // A cleared session starts from these two. While a parallel slice is the current one, it stays so.
    if t.data["currentSlice"] == id || t.data["currentSlice"].is_null() {
        t.data["next"] = match ready.first() {
            Some(first) => {
                t.data["currentSlice"] = json!(first);
                json!(format!("phase 3: start {first}"))
            }
            None => json!(format!("phase 3: {next}")),
        };
    }
    t.save()?;
    let clear = crate::context::clear_line(key).map(|line| format!("\n{line}"));
    Ok(format!(
        "\nSLICE DONE {id}, {next}{}",
        clear.unwrap_or_default()
    ))
}
/// Whether the move just made is a clear point: G1 closed, or the evidence complete.
pub fn clear_point(s: &Value) -> bool {
    let last = &s["lastTransition"];
    last["from"] == "g1" && last["to"] == "code"
        || last["from"] == "verify" && last["to"] == "review"
}
pub fn transition(t: &mut Ticket, a: &Args, cfg: &Value, real_api: bool) -> Output {
    let s = &mut t.data;
    let problems = |s: &Value| {
        let mut problems = state::problems(s, "", real_api);
        problems.extend(state::retro_file(s, cfg));
        problems
    };
    let sets = a.has("set") || a.has("push");
    let green = sets && problems(s).is_empty();
    for op in ["set", "push"] {
        for raw in a.all(op) {
            if let Err(error) = apply(s, op, raw) {
                return Ok((1, format!("TRANSITION RED: {error}")));
            }
        }
    }
    if sets {
        state::validate_shape(s)?;
        let problems = problems(s);
        if green && !problems.is_empty() {
            return Ok(red("state", problems, "TRANSITION RED"));
        }
    }
    let at = now();
    let to = a.get("to");
    let repair = a.has("repair");
    if repair {
        if !matches!(text(&s["phase"]), "ship" | "publish" | "done") || to != "code" {
            return Err("--repair requires ship, publish or legacy done -> code".into());
        }
        for id in a.all("repair") {
            let slice = s["slices"]
                .as_array_mut()
                .and_then(|v| v.iter_mut().find(|x| x["id"] == id.as_str()))
                .ok_or_else(|| format!("unknown repair slice {id}"))?;
            slice["status"] = json!("todo");
        }
        s["currentSlice"] = json!(a.all("repair").next().unwrap());
        s["delta"] = Value::Null;
        s["respecFrom"] = Value::Null;
    }
    // Any return to implementation invalidates the previous review.
    if present(&s["gates"]["g2"])
        && (repair
            || to == "g2"
            || matches!(text(&s["phase"]), "g2" | "ship") && to == "code"
            || s["phase"] == "respec" && !matches!(to, "ship" | "publish" | "done"))
    {
        s["gates"]["g2"] = Value::Null
    }
    let gate = a.get("gate");
    if !gate.is_empty() {
        if s["phase"] != gate || !matches!((gate, to), ("g1", "code" | "g2") | ("g2", "ship")) {
            return Err(format!(
                "--gate {gate} must approve the matching gate transition"
            ));
        }
        if !s["gates"].is_null() && !s["gates"].is_object() {
            return Err("gates must be an object".into());
        }
        s["gates"][gate] = json!(&at[..10]);
    }
    let resolve = a.get("resolve-blocker");
    let problems = guards(s, to, real_api, resolve, repair);
    if !problems.is_empty() {
        return Ok(red("transition", problems, "TRANSITION RED"));
    }
    let from = text(&s["phase"]).to_owned();
    if to == "publish" && (from == "ship" || from == "respec" && s["respecFrom"] == "ship") {
        let commits = items(&s["commits"]);
        let head = crate::scope::git(&["rev-parse", "--verify", "HEAD"])?;
        let head = head.trim();
        if commits.last().is_none_or(|c| c["sha"] != head)
            || commits.iter().rev().skip(1).any(|c| c["sha"] == head)
            || s["shipBase"] == head
            || crate::scope::git(&["branch", "--show-current"])?.trim() != text(&s["branch"])
        {
            return Err("publish requires the new ticket commit at HEAD on state.branch".into());
        }
    }
    let reason = a.get("reason");
    let bug = s["type"] == "bug";
    let mut msg = format!("TRANSITION OK {from} -> {to}: {reason}");
    if let Some(file) = phase_file(to, bug).filter(|f| Some(*f) != phase_file(&from, bug)) {
        msg.push('\n');
        msg.push_str(&read_line(&skill_root()?, file));
    }
    agent::mark(s, &agent::detect(), &at)?;
    s["phase"] = json!(to);
    s["next"] = json!(a.get("next"));
    if s["blocked"].is_null() {
        s["blocked"] = json!([])
    }
    if !resolve.is_empty() {
        s["blocked"]
            .as_array_mut()
            .unwrap()
            .retain(|b| b["ac"] != resolve)
    }
    if repair {
        let errors = state::problems(s, "code", real_api);
        if !errors.is_empty() {
            return Ok(red("state", errors, "TRANSITION RED"));
        }
    }
    if from == "g2" && to == "ship" {
        s["shipStart"] = json!(items(&s["commits"]).len());
        s["shipBase"] = json!(crate::scope::git(&["rev-parse", "--verify", "HEAD"])
            .ok()
            .map(|x| x.trim().to_owned()));
    }
    if from == "ship" && matches!(to, "publish" | "done") {
        s["delta"] = Value::Null;
        s["respecFrom"] = Value::Null
    }
    s["lastTransition"] = json!({"from":from,"to":to,"at":at,"reason":reason});
    if s["transitions"].is_null() {
        s["transitions"] = json!([])
    }
    s["transitions"]
        .as_array_mut()
        .ok_or("transitions must be an array")?
        .push(json!({"from":from,"to":to,"at":at}));
    t.save()?;
    Ok((0, msg))
}
