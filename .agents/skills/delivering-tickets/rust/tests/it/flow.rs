//! Fewer calls and shorter sessions: checks that run when a phase is left, a slice closed by its own gate, and the
//! stop at a clear point.
use crate::common::*;
use serde_json::{json, Value};

const DESIGN: &str = ".delivery/proj-1/test-design.json";
const MOVE: [&str; 4] = ["--next", "n", "--reason", "r"];

fn args<'a>(command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    [&[command], &KEY[..], rest].concat()
}
fn design() -> String {
    pretty(&json!({"acs":[
        {"id":"AC01","traits":["business-rule"],"layers":["unit"],"cases":["10% over 100"]},
        {"id":"AC02","traits":["ui-change"],"layers":["component"],"cases":["total"]}]}))
}
fn planned(over: Value) -> Project {
    let mut s = json!({"slices":[
        {"id":"S1","status":"todo","dependsOn":[]},{"id":"S2","status":"todo","dependsOn":["S1"]}]});
    merge(&mut s, over);
    let (s, design) = (state(s), design());
    let config = json!({"commands":{"testFiles":"echo green"}});
    let files = [
        (SPEC_FILE, SPEC),
        (STATE, s.as_str()),
        (DESIGN, design.as_str()),
        ("src/discount.test.js", "x"),
        ("src/cart.test.js", "x"),
    ];
    Project::new(config, &files)
}

#[test]
fn leaving_a_phase_runs_its_checks_and_prints_only_what_is_red() {
    let p = planned(json!({}));
    let plan = args("transition-state", &[&["--to", "g1"], &MOVE[..]].concat());
    // The plan names a test that is written after G1, which is no reason to refuse.
    std::fs::remove_file(p.path("src/cart.test.js")).unwrap();
    p.write(DESIGN, "{\"acs\":[]}");
    p.write(
        SPEC_FILE,
        SPEC.replace("| AC02 | `src/cart.js`", "| AC09 | `src/cart.js`"),
    );
    let before = p.read(STATE);
    p.dt(&plan)
        .has("check-test-design:")
        .has("check-ac-trace:")
        .has("AC02: no row in the test table")
        .lacks("does not exist")
        .has("TRANSITION RED: plan stays open")
        .lacks("check-state");
    assert_eq!(p.read(STATE), before);
    p.write(DESIGN, design());
    p.write(SPEC_FILE, SPEC);
    p.dt(&plan)
        .code(0)
        .line("CHECKS OK (check-state, check-test-design, check-ac-trace)");
}

#[test]
fn a_move_saves_fields_in_the_same_write() {
    let p = planned(json!({"phase":"g1"}));
    let close = |set: &str| {
        let set = ["--to", "code", "--gate", "g1", "--set", set];
        p.dt(&args("transition-state", &[&set, &MOVE[..]].concat()))
    };
    let before = p.read(STATE);
    close("phase=ship").code(1).has("transition-state --to");
    close("retroFile=../x.md").code(1).has("TRANSITION RED");
    assert_eq!(p.read(STATE), before);
    close("currentSlice=S1").code(0);
    let s = p.json(STATE);
    assert_eq!(
        (&s["phase"], &s["currentSlice"]),
        (&json!("code"), &json!("S1"))
    );
}

#[test]
fn a_green_gate_closes_its_slice() {
    let p = planned(json!({"phase":"code","currentSlice":"S1","gates":{"g1":"2026-01-01"}}));
    let gate = |label: &str, files: &str| {
        let rest = [
            "--label",
            label,
            "--files",
            files,
            "--handoff",
            "use total()",
        ];
        p.dt(&args("slice-gate", &rest))
    };
    gate("final", "src/cart.test.js")
        .code(2)
        .has("--handoff needs the id of a slice");
    gate("S1", "src/none.test.js").code(1).lacks("SLICE DONE");
    assert_eq!(p.json(STATE)["slices"][0]["status"], "todo");
    gate("S1", "src/cart.test.js")
        .code(0)
        .line("SLICE DONE S1, ready: S2");
    // A session that is cleared now starts with the next slice.
    let s = p.json(STATE);
    assert_eq!(
        (&s["currentSlice"], &s["next"]),
        (&json!("S2"), &json!("phase 3: start S2"))
    );
    let slice = s["slices"][0].clone();
    assert_eq!(
        (&slice["status"], &slice["handoff"]),
        (&json!("done"), &json!("use total()"))
    );
    gate("S2", "src/cart.test.js")
        .code(0)
        .line("SLICE DONE S2, run the final check");
    assert_eq!(p.json(STATE)["next"], "phase 3: run the final check");
}

#[test]
fn a_handoff_that_is_too_long_is_refused_before_the_gate_runs() {
    let p = planned(json!({"phase":"code","currentSlice":"S1","gates":{"g1":"2026-01-01"}}));
    let before = p.read(STATE);
    let rest = [
        "--label",
        "S1",
        "--files",
        "src/cart.test.js",
        "--handoff",
        "1\n2\n3\n4\n5\n6",
    ];
    p.dt(&args("slice-gate", &rest))
        .code(2)
        .has("at most 5 lines");
    assert_eq!(p.read(STATE), before);
}

#[test]
fn a_parallel_slice_stays_the_current_one() {
    let p = planned(
        json!({"phase":"code","currentSlice":"S2","gates":{"g1":"2026-01-01"},"slices":[
        {"id":"S1","status":"code","dependsOn":[]},{"id":"S2","status":"code","dependsOn":[]}]}),
    );
    let rest = [
        "--label",
        "S1",
        "--files",
        "src/cart.test.js",
        "--handoff",
        "x",
    ];
    p.dt(&args("slice-gate", &rest)).code(0);
    assert_eq!(p.json(STATE)["currentSlice"], "S2");
}

/// One call of the main session that read `tokens`, most of them from the cache.
fn call(tokens: u64) -> Value {
    json!({"type":"assistant","isSidechain":false,"message":{"usage":{
        "input_tokens":1000,"cache_creation_input_tokens":2000,"cache_read_input_tokens":tokens - 3000}}})
}
/// Closes G1 in a session with this transcript.
fn closes_g1(lines: &[Value], env: &[(&str, &str)]) -> (Project, Run) {
    let p = planned(json!({"phase":"g1"}));
    let text: Vec<_> = lines.iter().map(Value::to_string).collect();
    p.write("home/.claude/projects/-demo/s-1.jsonl", text.join("\n"));
    let own = [
        ("CLAUDE_CODE_SESSION_ID", "s-1"),
        ("CLAUDE_CODE_ENTRYPOINT", "cli"),
    ];
    let rest = ["--to", "code", "--gate", "g1", "--set", "currentSlice=S1"];
    let run = p.dt_env(
        &args("transition-state", &[&rest, &MOVE[..]].concat()),
        &[&own, env].concat(),
    );
    run.code(0);
    (p, run)
}

#[test]
fn a_session_over_the_limit_stops_at_a_clear_point_and_the_next_one_goes_on() {
    let side =
        json!({"type":"assistant","isSidechain":true,"message":{"usage":{"input_tokens":9}}});
    let (p, run) = closes_g1(&[call(40_000), call(183_000), side], &[]);
    run.has("CLEAR NOW: context 183k tokens, limit 120k.")
        .has("delivering-tickets PROJ-1");
    // After /clear: a new session, the same phase, and the closed gate is not asked again.
    p.dt_env(
        &args("start-run", &["--agent", "claude"]),
        &[("CLAUDE_CODE_SESSION_ID", "s-2")],
    )
    .has("phases/3-code.md")
    .lacks("CLEAR NOW");
    assert_eq!(p.json(STATE)["gates"]["g1"].as_str().unwrap().len(), 10);
}

#[test]
fn a_session_is_not_stopped_without_a_reason() {
    let long = [call(183_000)];
    let compacted = json!({"type":"system","subtype":"compact_boundary"});
    type Case<'a> = (&'a str, &'a [Value], &'a [(&'a str, &'a str)]);
    let cases: [Case; 8] = [
        ("under the limit", &[call(183_000), call(90_000)], &[]),
        (
            "no call since the compaction",
            &[call(183_000), compacted],
            &[],
        ),
        (
            "a job without a person",
            &long,
            &[("CLAUDE_CODE_ENTRYPOINT", "sdk-cli")],
        ),
        ("switched off", &long, &[("DT_CLEAR_ABOVE", "0")]),
        ("a higher limit", &long, &[("DT_CLEAR_ABOVE", "200000")]),
        ("no transcript", &long, &[("CLAUDE_CODE_SESSION_ID", "s-9")]),
        (
            "Codex",
            &long,
            &[("DT_AGENT", "codex"), ("DT_SESSION_ID", "s-1")],
        ),
        (
            "Copilot",
            &long,
            &[("DT_AGENT", "copilot"), ("DT_SESSION_ID", "s-1")],
        ),
    ];
    for (name, lines, env) in cases {
        let (_, run) = closes_g1(lines, env);
        assert!(!run.all().contains("CLEAR NOW"), "{name}: {}", run.all());
    }
}

#[cfg(unix)]
#[test]
fn start_run_names_the_routine_tool_only_when_it_is_there() {
    use std::os::unix::fs::PermissionsExt;
    let p = planned(json!({}));
    let start = args("start-run", &["--agent", "codex"]);
    let path = std::env::var("PATH").unwrap();
    let clean: Vec<_> = std::env::split_paths(&path)
        .filter(|dir| !dir.join("auto-dev-routine").exists())
        .collect();
    let without = std::env::join_paths(&clean).unwrap().into_string().unwrap();
    p.dt_env(&start, &[("PATH", &without)]).lacks("ROUTINE");
    p.write("tools/auto-dev-routine", "#!/bin/sh\n");
    let tool = p.path("tools/auto-dev-routine");
    std::fs::set_permissions(tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    let with = format!("{}:{without}", p.path("tools").display());
    p.dt_env(&start, &[("PATH", &with)])
        .line("ROUTINE auto-dev-routine")
        .has("reference/routine.md");
}
