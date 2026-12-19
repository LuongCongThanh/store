//! Refusals and rare inputs that the golden cases do not reach. Each case asserts the behaviour, not only the exit code.
use crate::common::*;
use serde_json::{json, Value};

const MAP: &str = ".delivery/proj-1/evidence-map.json";
const DESIGN: &str = ".delivery/proj-1/test-design.json";
const REPORT: &str = include_str!("fixtures/report.md");

fn args<'a>(command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    [&[command], &KEY[..], rest].concat()
}
fn ticket(config: Value, over: Value) -> Project {
    let s = state(over);
    let files = [
        (STATE, s.as_str()),
        (SPEC_FILE, SPEC),
        ("src/discount.js", "a"),
        ("src/discount.test.js", "b"),
        ("src/cart.test.js", "c"),
    ];
    Project::new(config, &files)
}

#[test]
fn the_command_line_explains_wrong_usage() {
    let p = ticket(json!({}), json!({}));
    let version = format!("dt {}", env!("CARGO_PKG_VERSION"));
    p.dt(&["--version"]).code(0).line(&version);
    p.dt(&["set-state", "--help"])
        .code(0)
        .has("Usage: dt set-state --key <KEY>");
    for key in ["../other", "a\\b", "C:x", ".."] {
        p.dt(&["check-state", "--key", key])
            .code(2)
            .has("Expected a ticket key, not a path");
    }
    p.dt(&["check-state", "--key"]).code(2).has("needs a value");
    p.dt(&["check-state", "--key", "--expect-phase"])
        .code(2)
        .has("needs a value");
    p.dt(&["check-source-fingerprint", "--key", "NONE-1", "--check"])
        .code(2)
        .has("Missing state for NONE-1");
    p.dt(&["check-ship", "--key", "NONE-1"])
        .code(2)
        .has("Missing state for NONE-1");
    p.write("delivery.config.json", r#"{"paths":{"state":1}}"#);
    p.dt(&args("check-state", &[]))
        .code(2)
        .has("paths.state must be a string");
}

#[test]
fn set_state_refuses_fields_it_does_not_own_and_bad_indexes() {
    let slice = json!({"id":"S1","status":"todo"});
    let p = ticket(json!({}), json!({"slices":[slice]}));
    let before = p.read(STATE);
    for (change, message) in [
        (
            "gates.g1=2026-01-01",
            "gates is written by transition-state --gate",
        ),
        (
            "lastTransition=1",
            "lastTransition is written by transition-state",
        ),
        (
            "transitions=[]",
            "transitions is written by transition-state",
        ),
        ("sessions=[]", "sessions is written by start-run"),
        ("slices.5.status=done", "invalid array index 5"),
        (
            "slices.99999999999999999999999.status=done",
            "invalid array index",
        ),
    ] {
        p.dt(&args("set-state", &["--set", change]))
            .code(1)
            .has(message);
    }
    p.dt(&args("set-state", &["--set", "slices.0.dependsOn=S0"]))
        .code(2)
        .has("slices[0].dependsOn must be an array");
    assert_eq!(p.read(STATE), before);

    // The index after the last item appends.
    let second = r#"slices.1={"id":"S2","status":"todo"}"#;
    p.dt(&args("set-state", &["--set", second])).code(0);
    assert_eq!(p.json(STATE)["slices"][1]["id"], "S2");

    let p = ticket(json!({}), json!({"notes":"text"}));
    let restore = ["--restore-gate", "g1=2026-01-02", "--evidence", "spec Q1"];
    p.dt(&args("set-state", &restore))
        .code(1)
        .has("notes must be an object");
}

#[test]
fn transitions_refuse_unknown_phases_and_keep_the_state() {
    let go = |over: Value, to: &str, extra: &[&str]| {
        let p = ticket(json!({}), over);
        let before = p.read(STATE);
        let step = ["--to", to, "--next", "n", "--reason", "r"];
        let r = p.dt(&args("transition-state", &[&step, extra].concat()));
        assert_eq!(p.read(STATE) == before, r.code != 0);
        r
    };
    go(json!({"phase":"coding"}), "verify", &[])
        .code(1)
        .has("unknown source phase \"coding\"");
    go(json!({}), "shipped", &[])
        .code(1)
        .has("unknown target phase \"shipped\"");
    go(
        json!({"phase":"g1","gates":"yes"}),
        "code",
        &["--gate", "g1"],
    )
    .code(2)
    .has("gates must be an object");
    go(json!({"blocked":null}), "g1", &[]).code(0);
}

#[test]
fn start_run_reports_an_unusual_work_tree() {
    let run = ["start-run", "--key", "PROJ-1", "--agent", "codex"];
    let p = ticket(
        json!({"git":{"keyPattern":"("}}),
        json!({"phase":"spec","branch":null,"commits":[{"note":"no sha"}]}),
    );
    p.dt(&run)
        .code(1)
        .has("CONFIG INVALID git.keyPattern: invalid regex")
        .line("BRANCH not set yet (phase 1 step 0)");

    let open = json!({"id":"S1","status":"code","startedAt":"soon"});
    let p = ticket(
        json!({}),
        json!({"phase":"code","currentSlice":"S1","slices":[open]}),
    );
    p.git(&["checkout", "-q", "--detach"]);
    p.dt(&run)
        .code(1)
        .line("BRANCH RED: on (detached), state.branch is feat/PROJ-1-demo")
        .has("SLICE OPEN S1 (started NaN min ago)");
    p.dt(&args("check-ship", &[]))
        .code(1)
        .has("FAIL branch: on (detached), the ticket's integration branch is feat/PROJ-1-demo")
        .has("no branch checked out");
}

#[test]
fn check_ship_compares_with_the_pushed_branch_or_the_remote_base() {
    let p = ticket(json!({}), json!({}));
    p.git(&["switch", "-qc", "feat/PROJ-1-demo"]);
    p.commit("PROJ-1: work");
    p.git(&["branch", "other", "main"]);
    p.git(&["switch", "-q", "other"]);
    p.commit("Someone else: base moved");
    let moved = p.git(&["rev-parse", "HEAD"]);
    p.git(&["switch", "-q", "feat/PROJ-1-demo"]);
    p.dt(&args("check-ship", &[])).code(0).lacks("WARN base");

    p.git(&["update-ref", "refs/remotes/origin/main", &moved]);
    p.dt(&args("check-ship", &[]))
        .code(0)
        .has("WARN base: origin/main is not merged into feat/PROJ-1-demo");
    p.git(&["merge", "-q", "-m", "Merge base", "other"]);
    p.dt(&args("check-ship", &[])).code(0).lacks("WARN base");

    p.commit("foreign before the push");
    p.dt(&args("check-ship", &[])).code(1).has("foreign before");
    p.git(&["update-ref", "refs/remotes/origin/feat/PROJ-1-demo", "HEAD"]);
    p.dt(&args("check-ship", &[]))
        .code(0)
        .lacks("foreign before");

    for i in 0..12 {
        p.write(&format!("new/{i:02}.txt"), "x");
        p.git(&["add", "-A"]);
    }
    p.dt(&args("check-ship", &[]))
        .code(0)
        .has("new/09.txt (+2)");

    // Neither a remote nor the base branch: nothing to compare with.
    let p = ticket(json!({"git":{"baseBranch":"trunk"}}), json!({}));
    p.git(&["switch", "-qc", "feat/PROJ-1-demo"]);
    p.dt(&args("check-ship", &[])).code(0);
}

#[test]
fn ac_trace_reads_odd_tables() {
    let trace = |spec: &str, over: Value| {
        let p = ticket(json!({}), over);
        p.write(SPEC_FILE, spec);
        p
    };
    let empty = SPEC.replace("| AC0", "| Item ");
    trace(&empty, json!({}))
        .dt(&args("check-ac-trace", &[]))
        .code(2)
        .has("No AC rows read");
    let untested = SPEC.replace("`src/discount.test.js`: 10% over 100", "—");
    trace(&untested, json!({}))
        .dt(&args("check-ac-trace", &[]))
        .code(1)
        .has("AC01: needs a unit / component test");
    let huge = SPEC.replace("| AC02 | `src/cart.js`", "| AC02-AC99999 | `src/cart.js`");
    trace(&huge, json!({}))
        .dt(&args("check-ac-trace", &[]))
        .code(2)
        .has("ID range too large");

    let blocker = json!([{"ac":"AC02","decision":"continue"}]);
    let p = trace(SPEC, json!({"phase":"review","blocked":blocker}));
    p.write(
        "evidence/PROJ-1/INDEX.md",
        "| AC | Test | Kind | Result |\n| --- | --- | --- | --- |\n| AC01-AC02 | a | real | PASS |\n",
    );
    p.dt(&args("check-ac-trace", &[]))
        .code(1)
        .has("AC02: real-API PASS exists, resolve its blocker");
}

#[test]
fn a_report_needs_a_row_for_every_ac() {
    let p = ticket(json!({}), json!({}));
    let report = REPORT.replace("| AC01 | rule", "| Other | rule");
    p.write("docs/tickets/PROJ-1/PROJ-1-report.md", report);
    p.dt(&args("check-report", &[]))
        .code(1)
        .has("AC01: no row in section 2");
}

#[test]
fn test_design_refuses_malformed_manifests_and_tables() {
    let p = ticket(json!({}), json!({}));
    let entry =
        |id: &str| json!({"id":id,"traits":["business-rule"],"layers":["unit"],"cases":["total"]});
    let check = |design: Value| {
        p.write(DESIGN, design.to_string());
        p.dt(&args("check-test-design", &[]))
    };
    check(json!({"acs":"none"})).code(2).has("must be an array");
    let mut bad = entry("AC01");
    bad["traits"] = json!("business-rule");
    check(json!([bad, entry("AC02")]))
        .code(1)
        .has("AC01: traits must be an array of non-empty strings");
    let mut bad = entry("AC01");
    bad["traits"] = json!(["numeric-boundary"]);
    check(json!([bad, entry("AC02")]))
        .code(1)
        .has("AC01: numeric-boundary requires technique boundary-value");

    let both = json!([entry("AC01"), entry("AC02")]);
    let row = "| AC02 | `src/cart.js`";
    p.write(SPEC_FILE, SPEC.replace(row, "| AC01 | `src/cart.js`"));
    check(both.clone())
        .code(1)
        .has("AC01: duplicate rows in the test table")
        .has("AC02: missing from the test table");
    p.write(SPEC_FILE, SPEC.replace("| AC0", "| Item "));
    check(both).code(2).has("No AC rows read");
}

#[test]
fn the_gate_refuses_labels_and_keys_that_are_not_names() {
    let p = ticket(json!({}), json!({}));
    for label in ["a/b", "..", "c:d"] {
        p.dt(&args("slice-gate", &["--label", label]))
            .code(2)
            .has("Invalid gate label");
    }
    p.write(".delivery/a&b/state.json", r#"{"key":"A&B"}"#);
    p.dt(&["slice-gate", "--key", "A&B", "--label", "it-key"])
        .code(2)
        .has("Invalid ticket key for project commands");
    std::fs::remove_file(p.path(SPEC_FILE)).unwrap();
    p.dt(&args("slice-gate", &["--label", "it-no-spec"]))
        .code(1)
        .has("RED   scope")
        .has("Missing docs/tickets/PROJ-1/PROJ-1-spec.md");
}

fn playwright(title: &str, duration: u64, attachments: Value) -> String {
    let result = json!({"status":"passed","duration":duration,"attachments":attachments});
    json!({"suites":[{"specs":[{"title":title,"tests":[{"results":[result]}]}]}]}).to_string()
}

#[test]
fn evidence_keeps_the_latest_run_and_only_its_own_files() {
    let p = ticket(json!({"evidence":{"media":true}}), json!({}));
    let dir = "evidence/PROJ-1/e2e/AC02/tc-cart-001";
    p.write(MAP, r#"{"TC-CART-001":"AC02"}"#);
    p.write("shot.png", "new");
    let shots = json!([{"name":"screenshot","path":posix(&p.path("shot.png"))},{"name":"video","path":"gone.webm"}]);
    p.write("r.json", playwright("TC-CART-001:", 2000, shots));
    let collect = || p.dt(&args("collect-evidence", &["--results", "r.json"]));
    collect().code(0);
    let meta = p.json(&format!("{dir}/meta.json"));
    assert_eq!(
        meta["seconds"], 2,
        "whole seconds are written without a fraction"
    );
    let first = meta["files"][0].as_str().unwrap().to_string();
    assert_eq!(
        meta["files"].as_array().unwrap().len(),
        1,
        "a lost video is left out"
    );

    // A second run replaces the files of the first, and nothing else in the folder.
    p.write(&format!("{dir}/mine.txt"), "keep");
    p.write("r.json", playwright("TC-CART-001: total", 1500, json!([])));
    collect().code(0);
    assert!(!p.exists(&format!("{dir}/{first}")));
    assert!(p.exists(&format!("{dir}/mine.txt")));

    let mut meta = p.json(&format!("{dir}/meta.json"));
    meta["files"] = json!(["../../../../../src/discount.js"]);
    p.write(&format!("{dir}/meta.json"), meta.to_string());
    collect().code(2).has("Invalid media filename");
    assert!(p.exists("src/discount.js"));

    meta["test"] = json!("TC-CART-009");
    p.write(&format!("{dir}/meta.json"), meta.to_string());
    collect().code(2).has("Conflicting evidence directory");

    p.write(
        "delivery.config.json",
        r#"{"paths":{"evidence":"../outside"}}"#,
    );
    collect().code(2).has("Invalid evidence path");
    assert!(!p.exists("../outside"));
}

#[test]
fn a_missing_snapshot_is_a_changed_source() {
    let file = ".delivery/proj-1/sources/spec.md";
    let p = ticket(json!({}), json!({"sources":{"spec":{"snapshot":file}}}));
    p.write(file, "v1");
    p.dt(&args("check-source-fingerprint", &["--update"]))
        .code(0);
    std::fs::remove_file(p.path(file)).unwrap();
    p.dt(&args("check-source-fingerprint", &["--check"]))
        .code(1)
        .has(&format!("missing {file}"));
}

#[test]
fn a_question_mark_in_a_guard_is_one_character() {
    let p = ticket(json!({"guards":{"secretPaths":["key?.txt"]}}), json!({}));
    for f in ["a/key1.txt", "key12.txt", "key.txt"] {
        p.write(f, "x");
    }
    p.git(&["add", "-A"]);
    p.dt(&args("check-staged", &[]))
        .code(1)
        .has("secret file staged: a/key1.txt")
        .lacks("key12.txt")
        .lacks("key.txt\n");
}

#[test]
fn a_type_check_that_times_out_is_red() {
    let wait = if cfg!(windows) {
        "ping -n 6 127.0.0.1 >nul"
    } else {
        "exec sleep 5"
    };
    let p = ticket(json!({"gate":{"timeoutMs":300}}), json!({}));
    p.dt(&["scoped-typecheck", "src/discount.js", "--command", wait])
        .code(1)
        .has("the command timed out");
}

#[test]
fn start_run_suggests_what_the_project_still_lacks() {
    let run = ["start-run", "--key", "PROJ-1", "--agent", "codex"];
    let p = ticket(json!({}), json!({"phase":"code"}));
    let suggest = "CONFIG SUGGEST commands.testExclude";
    p.dt(&run).lacks(suggest).lacks("HOOKS of this project");

    p.write("pytest.ini", "[pytest]\n");
    p.write(".delivery/hooks/dt.lock", "version 0.0.1\nrepo x\n");
    // A runner alone is no reason: nothing is accepted red yet, or only planned E2E tests.
    p.write(
        STATE,
        state(json!({"phase":"code","acceptedRedTests":[{"id":"TC-A-001"}]})),
    );
    p.dt(&run).lacks(suggest);
    p.write(
        STATE,
        state(json!({"phase":"code","acceptedRedTests":[{"id":"old_rounding"}]})),
    );
    p.dt(&run)
        .has(r#"CONFIG SUGGEST commands.testExclude (pytest): -k "not ({patternOr})""#)
        .has("HOOKS of this project run dt 0.0.1")
        .has("install-hooks --upgrade --write");

    p.write(
        "delivery.config.json",
        pretty(&json!({"commands":{"testExclude":"-k \"not ({patternOr})\""}})),
    );
    let own = format!("version {}\nrepo x\n", env!("CARGO_PKG_VERSION"));
    p.write(".delivery/hooks/dt.lock", own);
    p.dt(&run).lacks(suggest).lacks("HOOKS of this project");
}

#[test]
fn onboarding_proposes_the_exclusion_of_each_test_runner() {
    for (files, line) in [
        (
            vec![("package.json", r#"{"devDependencies":{"vitest":"1"}}"#)],
            r#"COMMAND testExclude: -t "^(?!.*({pattern}))" (vitest, guess, confirm)"#,
        ),
        (
            vec![("pyproject.toml", "[tool.pytest.ini_options]\n")],
            r#"COMMAND testExclude: -k "not ({patternOr})" (pytest, guess, confirm)"#,
        ),
        (
            vec![("go.mod", "module x\n")],
            r#"COMMAND testExclude: -skip "{patternGo}" (go, guess, confirm)"#,
        ),
    ] {
        Project::bare(&files).dt(&["onboard", "--scan"]).has(line);
    }
    Project::bare(&[("pyproject.toml", "[project]\n")])
        .dt(&["onboard", "--scan"])
        .lacks("COMMAND testExclude");
}

#[test]
fn start_run_points_to_the_project_overlay() {
    let run = ["start-run", "--key", "PROJ-1", "--agent", "codex"];
    let overlay = ".agents/skills/delivering-tickets-demo/SKILL.md";
    let p = ticket(
        json!({"paths":{"overlay":overlay}}),
        json!({"phase":"code"}),
    );
    p.dt(&run).code(1).line(&format!(
        "CONFIG INVALID paths.overlay: {overlay} not found"
    ));
    p.write(overlay, "# demo rules\n");
    p.dt(&run).lacks("CONFIG INVALID").has(&format!(
        "READ {overlay} (the project's rules on top of this flow; they win where the two differ)"
    ));
    // Before the ticket has state, phase 1 needs the rules too.
    std::fs::remove_file(p.path(STATE)).unwrap();
    p.dt(&run)
        .has("NO STATE for PROJ-1")
        .has(&format!("READ {overlay}"));
}

#[test]
fn push_rejected_takes_merge_or_rebase_only() {
    let run = ["start-run", "--key", "PROJ-1", "--agent", "codex"];
    let p = ticket(
        json!({"git":{"pushRejected":"rebase"}}),
        json!({"phase":"code"}),
    );
    p.dt(&run).lacks("CONFIG INVALID");
    p.write(
        "delivery.config.json",
        pretty(&json!({"git":{"pushRejected":"squash"}})),
    );
    p.dt(&run).code(1).has("CONFIG INVALID git.pushRejected");
}

#[test]
fn start_run_lists_the_project_docs_of_each_phase() {
    let run = ["start-run", "--key", "PROJ-1", "--agent", "codex"];
    let docs = json!({"docs":{
        "standards":["CONTRIBUTING.md","docs/conventions/"],
        "testing":"docs/testing.md",
        "domain":"docs/business/",
        "ticketFlow":"docs/ticket-flow.md",
        "codeReview":"docs/code-review.md"
    }});
    let p = ticket(docs, json!({"phase":"code"}));
    p.write("CONTRIBUTING.md", "x");
    p.write("docs/conventions/b-api.md", "x");
    p.write("docs/conventions/a-style.md", "x");
    p.write("docs/conventions/notes.txt", "x");
    p.write("docs/conventions/backend/API.MD", "x");
    p.write("docs/testing.md", "x");
    p.dt(&run)
        .line("DOCS standards: CONTRIBUTING.md")
        .line("DOCS standards: docs/conventions/ (a-style.md, b-api.md, backend/API.MD)")
        .line("DOCS testing: docs/testing.md")
        .lacks("DOCS domain")
        .lacks("codeReview");

    p.write(STATE, state(json!({"phase":"ship"})));
    p.dt(&run)
        .line("DOCS ticketFlow: docs/ticket-flow.md (not found: fix config docs.ticketFlow)")
        .lacks("DOCS standards");

    std::fs::remove_file(p.path(STATE)).unwrap();
    p.dt(&run)
        .has("NO STATE for PROJ-1")
        .line("DOCS domain: docs/business/ (not found: fix config docs.domain)");
}
