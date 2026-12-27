//! Scope, trace, test design, evidence, gate, report, staged and ship checks.
use crate::common::*;
use serde_json::{json, Value};

const REPORT_FILE: &str = "docs/tickets/PROJ-1/PROJ-1-report.md";
const REPORT: &str = include_str!("fixtures/report.md");
const MAP: &str = ".delivery/proj-1/evidence-map.json";
const DESIGN: &str = ".delivery/proj-1/test-design.json";
/// Stands in for focused-test syntax: a project guard can forbid writing it, and the patterns come from the config.
const FOCUS: &str = "FOCUSED_TEST_MARKER";

fn args<'a>(command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    [&[command], &KEY[..], rest].concat()
}
fn project(config: Value, extra: &[(&str, &str)]) -> Project {
    let s = state(json!({}));
    let base = [
        (SPEC_FILE, SPEC),
        (STATE, s.as_str()),
        ("src/discount.js", "a"),
        ("src/discount.test.js", "b"),
        ("src/cart.test.js", "c"),
    ];
    Project::new(config, &[&base[..], extra].concat())
}

#[test]
fn check_scope() {
    let p = project(json!({"sharedPaths":["shared/"]}), &[]);
    p.write("src/discount.js", "edited");
    golden("check-scope/planned", &p, &args("check-scope", &[]));
    p.write("src/unplanned.js", "new");
    p.write("shared/x.js", "new");
    golden(
        "check-scope/unplanned and shared",
        &p,
        &args("check-scope", &[]),
    );
    p.write(STATE, state(json!({"userRequested":[{"files":["src/unplanned.js"]}],"acceptedPreexisting":["shared/"]})));
    golden(
        "check-scope/requested and accepted",
        &p,
        &args("check-scope", &[]),
    );
    let base = p.git(&["rev-parse", "HEAD"]);
    p.commit("PROJ-1: work");
    golden("check-scope/since head", &p, &args("check-scope", &[]));
    p.dt(&args("check-scope", &["--since", &base]))
        .code(0)
        .has("planned 1 · requested 1");
    std::fs::remove_file(p.path(SPEC_FILE)).unwrap();
    golden("check-scope/no spec", &p, &args("check-scope", &[]));
}

#[test]
fn check_scope_expects_changes_to_the_tickets_own_file() {
    let p = project(json!({}), &[]);
    p.write("docs/tasks/1-demo.md", "status: in-progress");
    p.write("docs/tasks/2-other.md", "status: done");
    let source = |kind: &str| {
        state(json!({"sources":{"ticket":{"kind":kind,"ref":"docs/tasks/1-demo.md"}}}))
    };
    for kind in ["markdown", "file"] {
        p.write(STATE, source(kind));
        p.dt(&args("check-scope", &[]))
            .code(1)
            .lacks("1-demo.md")
            .has("unplanned file docs/tasks/2-other.md");
    }
    // The ref of a tracker is an id or a URL, never a file of the project.
    p.write(STATE, source("jira"));
    p.dt(&args("check-scope", &[]))
        .has("unplanned file docs/tasks/1-demo.md");
}

#[test]
fn check_scope_sorts_every_kind_of_file() {
    let spec = SPEC.replace(
        "`src/cart.js`",
        "`src/cart.js` `src/shared/money.js` Cart.tsx `src/Đơn hàng.js`",
    );
    let config = json!({"sharedPaths":["src/shared/"],"localePaths":["locales/"]});
    let p = project(config, &[(SPEC_FILE, &spec)]);
    for f in [
        "src/discount.js",
        "src/discount.test.js",
        "src/components/Cart.tsx",
        "src/other.js",
        "src/other.test.js",
        "src/shared/money.js",
        "src/shared/date.js",
        "src/Đơn hàng.js",
        "evidence/PROJ-1/INDEX.md",
        "e2e/cart.spec.ts",
        "locales/en.json",
        "src/__snapshots__/a.snap",
        "GLOSSARY.md",
        "docs/adr/0001-x.md",
        ".delivery/retro-queue.md",
    ] {
        p.write(f, "new");
    }
    golden("check-scope/every kind", &p, &args("check-scope", &[]));
}

#[test]
fn check_scope_before_the_first_commit() {
    let p = Project::uncommitted(
        json!({}),
        &[
            (SPEC_FILE, SPEC),
            (STATE, &state(json!({}))),
            ("x.txt", "x"),
        ],
    );
    p.dt(&args("check-scope", &[]))
        .code(1)
        .line("FAIL scope: unplanned file x.txt: add it to its AC's plan row, or revert it");
}

#[test]
fn check_ac_trace() {
    let p = project(json!({}), &[]);
    golden("check-ac-trace/valid", &p, &args("check-ac-trace", &[]));
    let caps = json!({"capabilities":{"e2e":{"enabled":true},"real-api":{"enabled":true}},"docLimits":{"spec":12}});
    let p = project(caps, &[]);
    golden(
        "check-ac-trace/capabilities and size",
        &p,
        &args("check-ac-trace", &[]),
    );
    golden(
        "check-ac-trace/no real",
        &p,
        &args("check-ac-trace", &["--no-real"]),
    );
    let range = SPEC.replace("10% over 100 | —", "10% over 100 | TC-A-01..03");
    let p = project(json!({}), &[(SPEC_FILE, &range)]);
    p.write("e2e/cart.js", "TC-A-01 TC-A-020 TC-A-03");
    golden("check-ac-trace/range", &p, &args("check-ac-trace", &[]));
    std::fs::remove_file(p.path("src/cart.test.js")).unwrap();
    golden(
        "check-ac-trace/missing test file",
        &p,
        &args("check-ac-trace", &[]),
    );
    let rows = SPEC.replace("| AC02 | `src/cart.js`", "| AC09 | `src/cart.js`");
    golden(
        "check-ac-trace/row mismatch",
        &project(json!({}), &[(SPEC_FILE, &rows)]),
        &args("check-ac-trace", &[]),
    );
    let index = "| AC | Kind | Result |\n| --- | --- | --- |\n| AC01 | real | PASS |\n| AC09 | unit | PASS |\n| AC02 | unit | FAIL |\n";
    let review = state(json!({"phase":"review"}));
    let p = project(
        json!({}),
        &[(STATE, &review), ("evidence/PROJ-1/INDEX.md", index)],
    );
    golden("check-ac-trace/evidence", &p, &args("check-ac-trace", &[]));
}

#[test]
fn check_ac_trace_reads_only_test_files_in_the_unit_cell() {
    let cell = "`src/cart.test.js`: total shown with `Promise.all` from `cart.test.js`";
    let spec = SPEC.replace("`src/cart.test.js`: total shown", cell);
    let p = project(json!({}), &[(SPEC_FILE, &spec)]);
    p.dt(&args("check-ac-trace", &[]))
        .code(0)
        .lacks("Promise.all")
        .has("AC TRACE OK");
    std::fs::remove_file(p.path("src/cart.test.js")).unwrap();
    p.dt(&args("check-ac-trace", &[]))
        .code(1)
        .line("FAIL trace: AC02: test file src/cart.test.js does not exist");
}

#[test]
fn check_ac_trace_reads_a_full_plan() {
    let plan = "## 0. Slices\n\n| Slice | AC |\n| --- | --- |\n| S1 | AC01 |\n\n## 1. Changes per AC\n\n`src/x.js`\n\n## 2. Tests per AC\n\n| AC | Unit / component | E2E | Visual | Real API |\n| --- | --- | --- | --- | --- |\n| AC01–AC02 | `x.test.js` a \\| b | — | — | — |\n";
    let p = project(json!({}), &[("docs/tickets/PROJ-1/PROJ-1-plan.md", plan)]);
    golden("check-ac-trace/plan", &p, &args("check-ac-trace", &[]));
    p.write("x.test.js", "x");
    p.write("src/x.js", "x");
    p.dt(&args("check-ac-trace", &[])).code(0);
    p.dt(&args("check-scope", &[])).code(0).has("planned 1");
}

#[test]
fn check_test_design() {
    let ac = |over: Value| {
        let mut a =
            json!({"id":"AC01","traits":["business-rule"],"layers":["unit"],"cases":["total"]});
        merge(&mut a, over);
        a
    };
    let two = ac(json!({"id":"AC02","traits":["ui-change"],"layers":["component"]}));
    let technique = |name: &str, data: Value| {
        json!([
            ac(json!({"techniques":[name],"techniqueChecks":{name:data}})),
            two
        ])
    };
    let e2e = json!({"capabilities":{"e2e":{"enabled":true}}});
    let cases: Vec<(&str, Value, Value)> = vec![
        ("valid", json!({"acs":[ac(json!({})), two]}), json!({})),
        ("missing AC", json!([ac(json!({}))]), json!({})),
        (
            "not deliverable",
            json!([ac(json!({})), two, ac(json!({"id":"AC03"}))]),
            json!({}),
        ),
        (
            "duplicates",
            json!([ac(json!({})), ac(json!({}))]),
            json!({}),
        ),
        (
            "empty",
            json!([{"id":"X","traits":[],"layers":[],"cases":[]}]),
            json!({}),
        ),
        (
            "unknown names",
            json!([
                ac(
                    json!({"traits":["user-flow","nope"],"layers":["unit","warp"],"techniques":["magic"]})
                ),
                two
            ]),
            e2e.clone(),
        ),
        (
            "layer needs capability",
            json!([
                ac(json!({"traits":["user-flow"],"layers":["visual","visual"]})),
                two
            ]),
            json!({}),
        ),
        (
            "layer without plan row",
            json!([ac(json!({"layers":["unit","mocked-e2e"]})), two]),
            e2e,
        ),
        (
            "techniques without data",
            json!([
                ac(
                    json!({"techniques":["state-transition","decision-table","equivalence-partition","boundary-value"],"techniqueChecks":{}})
                ),
                two
            ]),
            json!({}),
        ),
        (
            "no technique checks",
            json!([ac(json!({"techniques":["boundary-value"]})), two]),
            json!({}),
        ),
        (
            "boundary",
            technique(
                "boundary-value",
                json!([{"variable":"total","points":["99","100","101"]}]),
            ),
            json!({}),
        ),
        (
            "boundary without points",
            technique("boundary-value", json!([{"variable":"x","points":[]}])),
            json!({}),
        ),
        (
            "partition",
            technique(
                "equivalence-partition",
                json!({"valid":["a"],"invalid":["b"]}),
            ),
            json!({}),
        ),
        (
            "decision table",
            technique(
                "decision-table",
                json!({"conditions":["a","b"],"rules":[{"when":{"a":1,"b":2},"outcome":"o"},{"when":{"a":0,"b":2},"outcome":"p"}]}),
            ),
            json!({}),
        ),
        (
            "decision table incomplete",
            technique(
                "decision-table",
                json!({"conditions":["a","b"],"rules":[{"when":{"a":1},"outcome":"o"},{"when":{"a":0,"b":1},"outcome":"p"}]}),
            ),
            json!({}),
        ),
        (
            "state transition",
            technique(
                "state-transition",
                json!({"valid":[{"from":"A","event":"e","to":"B","outcome":"o"}],"invalid":[{"from":"B","event":"e","outcome":"no"}]}),
            ),
            json!({}),
        ),
        (
            "state transition empty",
            technique("state-transition", json!({"valid":[],"invalid":[]})),
            json!({}),
        ),
    ];
    for (name, design, config) in cases {
        let p = project(config, &[(DESIGN, &design.to_string())]);
        golden(
            &format!("check-test-design/{name}"),
            &p,
            &args("check-test-design", &[]),
        );
    }
    golden(
        "check-test-design/missing",
        &project(json!({}), &[]),
        &args("check-test-design", &[]),
    );
}

fn results(root: &str) -> String {
    json!({"suites":[{
        "specs":[
            {"title":"TC-CART-001: shows the server total Đơn hàng","tests":[{"results":[
                {"status":"failed","duration":100,"errors":[{"message":"old"}]},
                {"status":"passed","duration":900,"attachments":[
                    {"name":"step-cart opened","path":format!("{root}/raw/1.png")},
                    {"name":"screenshot","path":format!("{root}/raw/shot.png")},
                    {"name":"video","path":format!("{root}/raw/v.webm")},
                    {"name":"trace","path":format!("{root}/raw/t.zip")},
                    {"name":"step-total shown","path":format!("{root}/raw/3.png")},
                    {"name":"stdout","path":format!("{root}/raw/out.txt")},
                    {"name":"video"}]}]}]},
            {"title":"unrelated smoke test","tests":[{"results":[{"status":"passed","duration":10}]}]}],
        "suites":[{"specs":[
            {"title":"[TC-CART-002] hides the total on error","tests":[{"results":[{"status":"failed","duration":300,"errors":[{"message":"\u{1b}[31mError: total | missing\u{1b}[39m\n  at x"}]}]},{"results":[]}]}]}]
    }]})
    .to_string()
}

#[test]
fn collect_evidence() {
    let old = |ac: &str, id: &str| {
        json!({"ac":ac,"test":id,"title":"old","kind":"e2e","result":"PASS","error":"","files":[]})
            .to_string()
    };
    let map = json!({"TC-CART-001":"AC02","TC-CART-002":"AC02","src/discount.test.js":"AC01","src/gone.test.js":"AC01"}).to_string();
    let p = project(
        json!({"evidence":{"media":false,"maxFileMB":5}}),
        &[
            (MAP, &map),
            (
                ".delivery/proj-1/logs/gate/verify/summary.md",
                "# Gate verify\n\nGATE GREEN\n",
            ),
            (
                "evidence/PROJ-1/e2e/AC09/tc-old-001/meta.json",
                &old("AC09", "TC-OLD-001"),
            ),
            (
                "evidence/PROJ-1/e2e/AC01/tc-moved-001/meta.json",
                &old("AC01", "TC-MOVED-001"),
            ),
        ],
    );
    for f in ["1.png", "shot.png", "v.webm", "t.zip", "3.png", "out.txt"] {
        p.write(&format!("raw/{f}"), format!("bytes of {f}"));
    }
    p.write("results.json", results(&posix(&p.root)));
    golden(
        "collect-evidence/without media",
        &p,
        &args("collect-evidence", &["--results", "results.json"]),
    );
    p.write(
        "delivery.config.json",
        r#"{"evidence":{"media":true,"maxFileMB":0.000001}}"#,
    );
    golden(
        "collect-evidence/media and large files",
        &p,
        &args(
            "collect-evidence",
            &["--results", "results.json", "--kind", "real"],
        ),
    );
    golden(
        "collect-evidence/bad kind",
        &p,
        &args("collect-evidence", &["--kind", "mocked"]),
    );
    golden(
        "collect-evidence/extra path",
        &p,
        &args("collect-evidence", &["--results", "results.json", "b.json"]),
    );
}

#[test]
fn collect_evidence_maps_gate_steps_to_acs() {
    let map = json!({"step:script:conventions":"AC01","step:script:swagger":"AC02","step:script:secrets":"AC02"}).to_string();
    let summary = "# Gate verify\n\n| Step | Status | Time | Log / note |\n| --- | --- | --- | --- |\n| script:conventions | GREEN | 1.2 s | `a.log` |\n| script:swagger | RED | 0.4 s | `b.log` |\n\nGATE RED\n";
    let p = project(
        json!({}),
        &[
            (MAP, &map),
            (".delivery/proj-1/logs/gate/verify/summary.md", summary),
        ],
    );
    p.dt(&args("collect-evidence", &[]))
        .code(0)
        .has("INDEX: evidence/PROJ-1/INDEX.md (3 rows, 2 FAIL)")
        .lacks("unmapped");
    let index = std::fs::read_to_string(p.path("evidence/PROJ-1/INDEX.md")).unwrap();
    assert!(
        index.contains("| AC01 | step:script:conventions | step | PASS | — |"),
        "{index}"
    );
    assert!(index.contains("| AC02 | step:script:swagger | step | FAIL | step script:swagger is RED in the verify gate |"), "{index}");
    assert!(index.contains("| AC02 | step:script:secrets | step | FAIL | step script:secrets did not run in the verify gate |"), "{index}");
}

#[test]
fn collect_evidence_reads_vitest_json() {
    let map = json!({"TC-API-001":"AC01","TC-API-002":"AC02","TC-API-003":"AC02"}).to_string();
    let p = project(json!({}), &[(MAP, &map)]);
    let report = json!({"testResults":[
        {"assertionResults":[
            {"title":"TC-API-001 (AC01): returns 201","status":"passed","duration":1234.5,"failureMessages":[]},
            {"title":"TC-API-002: rejects a bad total","status":"failed","duration":50,"failureMessages":["\u{1b}[31mError: expected 400\u{1b}[39m\n  at x"]}]},
        {"assertionResults":[
            {"title":"TC-API-003 later","status":"pending","failureMessages":[]},
            {"title":"HTTP-2 is not a test id","status":"passed","failureMessages":[]}]}]});
    p.write("vitest.json", report.to_string());
    p.dt(&args("collect-evidence", &["--results", "vitest.json"]))
        .code(0)
        .line("PASS e2e/AC01/tc-api-001")
        .line("FAIL e2e/AC02/tc-api-002")
        .line("unmapped (not collected): HTTP-2 is not a test id")
        .lacks("tc-api-003");
    let meta = |at: &str| p.json(&format!("evidence/PROJ-1/e2e/{at}/meta.json"));
    assert_eq!(meta("AC01/tc-api-001")["seconds"], json!(1.2));
    assert_eq!(meta("AC01/tc-api-001")["error"], "");
    assert_eq!(meta("AC02/tc-api-002")["error"], "Error: expected 400");
}

/// fashion-store-cms retro 2: a `<file>#<title>` key was taken for a test file and failed as "test file not found".
#[test]
fn collect_evidence_maps_a_file_and_title_key() {
    let map =
        json!({"e2e/colors.spec.ts#saves a color":"AC01","e2e/sizes.spec.ts#saves a color":"AC02"})
            .to_string();
    let p = project(json!({}), &[(MAP, &map)]);
    let report = json!({"suites":[{"file":"colors.spec.ts","specs":[
        {"title":"saves a color","file":"e2e/colors.spec.ts","tests":[{"results":[{"status":"passed","duration":10}]}]}]}]});
    p.write("pw.json", report.to_string());
    p.dt(&args("collect-evidence", &["--results", "pw.json"]))
        .code(0)
        .has("PASS e2e/AC01/")
        .has("(1 rows, 0 FAIL)")
        .lacks("test file not found")
        .lacks("unmapped");
}

/// fashion-store-cms retro 2: a real-API script's results never reached INDEX, so check-ac-trace was red at ship.
#[test]
fn collect_evidence_reads_a_scripts_own_results() {
    let map = json!({"REAL-A-001":"AC01","REAL-A-002":"AC02"}).to_string();
    let p = project(json!({}), &[(MAP, &map)]);
    let report = json!({"tests":[
        {"title":"REAL-A-001: invitation is accepted","status":"passed"},
        {"title":"REAL-A-002: expired link is refused","status":"failed","error":"expected 410, got 200"},
        {"title":"REAL-A-003: not run","status":"skipped"}]});
    p.write("real-a.json", report.to_string());
    p.dt(&args(
        "collect-evidence",
        &["--kind", "real", "--results", "real-a.json"],
    ))
    .code(0)
    .line("PASS real/AC01/real-a-001")
    .line("FAIL real/AC02/real-a-002")
    .lacks("REAL-A-003");
    let meta = p.json("evidence/PROJ-1/real/AC02/real-a-002/meta.json");
    assert_eq!(meta["error"], "expected 410, got 200");
}

/// be-demo retro 7: titles start with the rule code and end with the test id, so a map keyed by test id gave no row.
#[test]
fn collect_evidence_reads_a_test_id_at_the_end_of_a_title() {
    let map =
        json!({"TC-CLOCK-012":"AC01","TC-CLOCK-013":"AC02","TC-CLOCK-099":"AC02"}).to_string();
    let p = project(json!({}), &[(MAP, &map)]);
    let case =
        |title: &str| json!({"title":title,"status":"passed","duration":1,"failureMessages":[]});
    let report = json!({"testResults":[{"assertionResults":[
        case("BR-AUTH-05: a stale clock is refused [TC-CLOCK-012]"),
        case("[TC-CLOCK-013] ADR 0007: the clock is injected"),
        case("BR-AUTH-06: no test id here")]}]});
    p.write("vitest.json", report.to_string());
    p.dt(&args("collect-evidence", &["--results", "vitest.json"]))
        .code(0)
        .line("PASS e2e/AC01/tc-clock-012")
        .line("PASS e2e/AC02/tc-clock-013")
        .line("unmapped (not collected): BR-AUTH-06: no test id here")
        .has("WARN map keys no result matched")
        .has(": TC-CLOCK-099");
    let meta = p.json("evidence/PROJ-1/e2e/AC01/tc-clock-012/meta.json");
    assert_eq!(meta["test"], "TC-CLOCK-012");
    // A later run that collects only TC-CLOCK-099 keeps the earlier rows: no key is reported then.
    let report = json!({"testResults":[{"assertionResults":[case("TC-CLOCK-099: late")]}]});
    p.write("vitest.json", report.to_string());
    p.dt(&args("collect-evidence", &["--results", "vitest.json"]))
        .code(0)
        .has("(3 rows, 0 FAIL)")
        .lacks("WARN map keys");
}

/// Issue #16: a title with `/` was read as a test file and failed as "test file not found".
#[test]
fn collect_evidence_reads_a_title_with_a_slash_as_a_title() {
    let map = json!({"BR-CAT-06: weight is in g/m":"AC01","src/cart.test.js":"AC02"}).to_string();
    let p = project(
        json!({}),
        &[
            (MAP, &map),
            ("src/cart.test.js", "test"),
            (
                ".delivery/proj-1/logs/gate/verify/summary.md",
                "# Gate verify\n\nGATE GREEN\n",
            ),
        ],
    );
    let report = json!({"testResults":[{"assertionResults":[
        {"title":"BR-CAT-06: weight is in g/m","status":"passed","duration":1,"failureMessages":[]}]}]});
    p.write("vitest.json", report.to_string());
    p.dt(&args("collect-evidence", &["--results", "vitest.json"]))
        .code(0)
        .has("PASS e2e/AC01/")
        .has("(2 rows, 0 FAIL)")
        .lacks("test file not found")
        .lacks("WARN map keys");
}

/// be-demo retro 7: a map written AC → test gave no row and no error.
#[test]
fn collect_evidence_refuses_a_reversed_or_unusable_map() {
    for (map, says) in [
        (
            json!({"AC01":"step:script:conventions"}),
            r#""AC01": "step:script:conventions" is reversed"#,
        ),
        (json!({"AC02":"TC-CART-001"}), "is reversed"),
        (
            json!({"TC-CART-001":"cart"}),
            r#"maps to "cart", not to AC ids"#,
        ),
        (json!({"TC-CART-001":["AC01"]}), "not to AC ids"),
    ] {
        let p = project(json!({}), &[(MAP, &map.to_string())]);
        let before = p.snapshot();
        p.dt(&args("collect-evidence", &[]))
            .code(2)
            .has("evidence-map.json: ")
            .has(says);
        assert_eq!(p.snapshot(), before);
    }
}

/// A file that fails outside its tests must not leave the PASS of an earlier run as proof.
#[test]
fn collect_evidence_fails_the_tests_of_a_file_that_did_not_run() {
    let map = json!({"TC-API-001":"AC01","TC-API-002":"AC02","TC-API-0020":"AC02"}).to_string();
    let spec = "test/orders.e2e-spec.ts";
    let p = project(
        json!({}),
        &[
            (MAP, &map),
            (spec, "it('TC-API-001: a')\nit('TC-API-002: b')"),
        ],
    );
    let collect = |status: &str, message: &str, cases: serde_json::Value| {
        let name = format!("{}/{spec}", posix(&p.root));
        let report = json!({"testResults":[{"name":name,"status":status,"message":message,"assertionResults":cases}]});
        p.write("vitest.json", report.to_string());
        p.dt(&args("collect-evidence", &["--results", "vitest.json"]))
    };
    let case = |title: &str, status: &str| json!({"title":title,"status":status,"duration":1,"failureMessages":[]});
    let passed = json!([
        case("TC-API-001: a", "passed"),
        case("TC-API-002: b", "passed")
    ]);
    let meta = |at: &str| p.json(&format!("evidence/PROJ-1/e2e/{at}/meta.json"));

    // The file cannot be loaded: no test is reported, so its ids come from its source.
    collect("passed", "", passed.clone()).has("2 rows, 0 FAIL");
    collect(
        "failed",
        "\u{1b}[31mCannot find module 'x'\u{1b}[39m\n  at y",
        json!([]),
    )
    .code(0)
    .has("WARN test file failed: ")
    .has("Cannot find module 'x'")
    .line("FAIL e2e/AC01/tc-api-001")
    .line("FAIL e2e/AC02/tc-api-002")
    .lacks("tc-api-0020")
    .has("2 rows, 2 FAIL");
    assert_eq!(meta("AC01/tc-api-001")["error"], "Cannot find module 'x'");

    // `beforeAll` fails: the tests are reported as skipped.
    collect("passed", "", passed).has("2 rows, 0 FAIL");
    let skipped = json!([
        case("TC-API-001: a", "skipped"),
        case("TC-API-002: b", "pending")
    ]);
    collect("failed", "", skipped)
        .line("FAIL e2e/AC01/tc-api-001")
        .line("FAIL e2e/AC02/tc-api-002");
    assert_eq!(
        meta("AC02/tc-api-002")["error"],
        "the test file failed to run"
    );

    // A failing test explains the file's status: the skipped one was left out on purpose.
    let mixed = json!([
        case("TC-API-001: a", "failed"),
        case("TC-API-002: b", "skipped")
    ]);
    collect("failed", "", mixed)
        .line("FAIL e2e/AC01/tc-api-001")
        .lacks("WARN test file failed")
        .lacks("FAIL e2e/AC02/tc-api-002");
}

#[test]
fn collect_evidence_without_inputs() {
    let p = project(json!({}), &[]);
    golden(
        "collect-evidence/no map",
        &p,
        &args("collect-evidence", &[]),
    );
    p.write(MAP, r#"{"src/cart.test.js":"AC02"}"#);
    golden(
        "collect-evidence/no verify gate",
        &p,
        &args("collect-evidence", &[]),
    );
}

#[test]
fn evidence_is_pruned_only_for_acs_gone_from_the_spec() {
    let meta = |ac: &str| {
        json!({"ac":ac,"test":"TC-9","title":"Old","kind":"e2e","result":"PASS","files":[]})
            .to_string()
    };
    let removed = SPEC.replace("| Show server total |", "| REMOVED: show server total |");
    let p = project(json!({}), &[(MAP, "{}"), (SPEC_FILE, &removed)]);
    for ac in ["AC01", "AC02", "AC01-AC02", "AC99"] {
        p.write(
            &format!("evidence/PROJ-1/e2e/{ac}/tc-9/meta.json"),
            meta(ac),
        );
    }
    p.write("evidence/PROJ-1/meta.json", "{}");
    p.dt(&args("collect-evidence", &[])).code(0);
    let kept = |ac: &str| p.exists(&format!("evidence/PROJ-1/e2e/{ac}/tc-9/meta.json"));
    assert_eq!(
        ["AC01", "AC02", "AC01-AC02", "AC99"].map(kept),
        [true, false, true, false]
    );
    assert!(p.exists("evidence/PROJ-1/meta.json"));

    let p = project(json!({}), &[(MAP, "{}"), (SPEC_FILE, "")]);
    p.write("evidence/PROJ-1/e2e/AC99/tc-9/meta.json", meta("AC99"));
    p.dt(&args("collect-evidence", &[])).code(0);
    assert!(
        p.exists("evidence/PROJ-1/e2e/AC99/tc-9/meta.json"),
        "no readable spec must never prune"
    );
}

#[test]
fn evidence_never_leaves_its_folder() {
    let p = project(
        json!({}),
        &[
            (MAP, r#"{"TC-CART-001":"../../../../outside"}"#),
            ("outside/keep", "important"),
        ],
    );
    p.write("results.json", results(&posix(&p.root)));
    let before = p.snapshot();
    p.dt(&args("collect-evidence", &["--results", "results.json"]))
        .code(2);
    assert_eq!(p.snapshot(), before);
}

#[test]
fn check_report() {
    let blocked = |decision: &str| {
        state(
            json!({"blocked":[{"ac":"AC02","summary":"s","since":"2026-01-01","request":"r","recheck":"c","decision":decision,"resumePhase":"verify"}]}),
        )
    };
    let p = project(
        json!({}),
        &[(REPORT_FILE, REPORT), (STATE, &blocked("continue"))],
    );
    golden("check-report/valid", &p, &args("check-report", &[]));
    p.write(
        REPORT_FILE,
        REPORT.replace("AC02 waits for the totals API.", "Nothing."),
    );
    golden("check-report/no request", &p, &args("check-report", &[]));
    p.write(REPORT_FILE, REPORT.replace("| ✅ |", "| maybe |"));
    golden("check-report/bad result", &p, &args("check-report", &[]));
    p.write(STATE, state(json!({})));
    p.write("delivery.config.json", r#"{"docLimits":{"report":100}}"#);
    let broken = REPORT
        .replace("unit 4/4 · e2e 0/0", "unit <n>/<n>")
        .replace("| ✅ | `evidence/PROJ-1/INDEX.md` |", "| ✅ | — |")
        .replace("npm test", "")
        .replace("## 6. Data left on shared environments\n\nNone.\n\n", "")
        .replace(
            "All good.",
            "`<code>` <br> <https://x> <!-- c -->\n```\n<in fence>\n```\n<yyyy-mm-dd>\n\n### Empty",
        );
    p.write(REPORT_FILE, broken);
    golden("check-report/every gap", &p, &args("check-report", &[]));
    std::fs::remove_file(p.path(REPORT_FILE)).unwrap();
    golden("check-report/missing", &p, &args("check-report", &[]));
}

/// Vietnamese text takes up to three bytes per letter; the caps limit what a reader reads.
#[test]
fn size_caps_count_characters() {
    let (spec, report) = (
        SPEC.to_owned() + &"ệ".repeat(500),
        REPORT.to_owned() + &"ệ".repeat(500),
    );
    let sizes = [spec.chars().count(), report.chars().count()];
    // The report fixture shows AC02 as blocked.
    let blocked = state(
        json!({"blocked":[{"ac":"AC02","summary":"s","since":"2026-01-01","request":"r","recheck":"c","decision":"continue","resumePhase":"verify"}]}),
    );
    let p = project(
        json!({"docLimits":{"spec":sizes[0],"report":sizes[1]}}),
        &[
            (SPEC_FILE, &spec),
            (REPORT_FILE, &report),
            (STATE, &blocked),
        ],
    );
    p.dt(&args("check-report", &[]))
        .code(0)
        .line(&format!("REPORT OK ({} chars)", sizes[1]));
    p.dt(&args("check-ac-trace", &[]))
        .has(&format!("spec {} chars", sizes[0]))
        .lacks("over the");
    p.write(
        "delivery.config.json",
        json!({"docLimits":{"spec":sizes[0]-1,"report":sizes[1]-1}}).to_string(),
    );
    p.dt(&args("check-report", &[]))
        .code(1)
        .has(&format!("report is {} chars, over the cap", sizes[1]));
    p.dt(&args("check-ac-trace", &[]))
        .code(1)
        .has(&format!("is {} chars, over the spec cap", sizes[0]));
}

#[test]
fn spec_decision() {
    let cases: [(&str, &str, &[&str]); 9] = [
        (
            "edit",
            SPEC,
            &[
                "--q",
                "Q1",
                "--decision",
                "round down | floor",
                "--source",
                "người dùng G1, 2026-01-02",
            ],
        ),
        (
            "unknown question",
            SPEC,
            &["--q", "Q9", "--decision", "x", "--source", "y"],
        ),
        (
            "no section",
            "# x",
            &["--q", "Q1", "--decision", "x", "--source", "y"],
        ),
        (
            "no table",
            "## 5. Q\n\nnone\n",
            &["--q", "Q1", "--decision", "x", "--source", "y"],
        ),
        (
            "add",
            SPEC,
            &["--add", "| Q2 | AC02 | a | b | c | d | e | no |"],
        ),
        ("add short row", SPEC, &["--add", "| Q2 | AC01 | New |"]),
        ("duplicate", SPEC, &["--add", "| Q1 | AC01 | New |"]),
        ("not a row", SPEC, &["--add", "not a row"]),
        ("usage", SPEC, &[]),
    ];
    for (name, spec, rest) in cases {
        let p = project(json!({}), &[(SPEC_FILE, spec)]);
        golden(
            &format!("spec-decision/{name}"),
            &p,
            &args("spec-decision", rest),
        );
    }
}

#[test]
fn check_staged() {
    let guards = json!({"guards":{"generatedPaths":["out/"],"forbiddenTestPatterns":[FOCUS]},"evidence":{"maxFileMB":0.00001}});
    let p = project(guards, &[]);
    golden(
        "check-staged/nothing staged",
        &p,
        &args("check-staged", &[]),
    );
    let token = format!("token \"{JWT}\"");
    for (f, text) in [
        (".env", "SECRET=1"),
        ("config/.auth/user.json", "{}"),
        ("certs/key.pem", "x"),
        ("src/env.ts", "fine"),
        ("out/file.tmp", "artifact"),
        ("evidence/PROJ-1/v.webm", "0123456789abcdef"),
        ("evidence/PROJ-1/ok.webm", "0123456789abcdef"),
        (".delivery/proj-1/logs/x.md", &token),
        ("src/Đơn hàng.test.js", FOCUS),
        ("src/a.js", FOCUS),
    ] {
        p.write(f, text);
    }
    p.write(
        STATE,
        state(json!({"approvedLargeFiles":["evidence/PROJ-1/ok.webm"]})),
    );
    p.git(&["add", "-A", "-f"]);
    golden("check-staged/every guard", &p, &args("check-staged", &[]));
    golden("check-staged/fix", &p, &args("check-staged", &["--fix"]));
}

#[test]
fn default_guards_catch_focused_tests() {
    let p = project(json!({}), &[]);
    let focused = ["it", "test", "describe"].map(|f| format!("{f}.{}(\"x\",()=>{{}});", "only"));
    for text in focused.iter().chain([&format!("{}it('x')", 'x')]) {
        p.write("src/cart.test.js", text);
        p.git(&["add", "-A"]);
        p.dt(&args("check-staged", &[]))
            .code(1)
            .has("focused or skipped test in src/cart.test.js");
    }
    p.write("src/cart.test.js", "it('works', () => {});\n");
    p.git(&["add", "-A"]);
    p.dt(&args("check-staged", &[])).code(0);
}

/// be-demo retro 7: a skip already on the base blocked every later commit to that file.
#[test]
fn check_staged_reads_only_the_lines_a_commit_adds() {
    let p = project(json!({}), &[]);
    let skipped = format!("it.{}('later', () => {{}});\n", "skip");
    p.write("src/cart.test.js", &skipped);
    p.commit("a skipped test on the base");
    p.write(
        "src/cart.test.js",
        format!("{skipped}it('works', () => {{}});\n"),
    );
    p.git(&["add", "-A"]);
    p.dt(&args("check-staged", &[]))
        .code(0)
        .lacks("focused or skipped");
    p.write(
        "src/cart.test.js",
        format!("{skipped}it.{}('new', () => {{}});\n", "only"),
    );
    p.git(&["add", "-A"]);
    p.dt(&args("check-staged", &[]))
        .code(1)
        .has("focused or skipped test in src/cart.test.js");
}

/// Issue #18: `slices[0].status` wrote a literal key `slices[0]` and printed SET OK.
#[test]
fn set_state_refuses_a_bracket_path() {
    let p = project(json!({}), &[]);
    p.write(
        STATE,
        state(json!({"slices":[{"id":"S1","status":"todo"}]})),
    );
    let before = p.snapshot();
    p.dt(&args("set-state", &["--set", "slices[0].status=done"]))
        .code(1)
        .has("SET RED: slices[0].status: use slices.0 or slices.<id>, not slices[0]");
    assert_eq!(p.snapshot(), before);
    p.dt(&args("set-state", &["--set", "slices.0.status=done"]))
        .code(0);
    assert_eq!(p.json(STATE)["slices"][0]["status"], "done");
}

#[test]
fn test_files_follow_the_default_pattern() {
    let p = project(json!({"guards":{"forbiddenTestPatterns":[FOCUS]}}), &[]);
    let tests = [
        "src/a.test.ts",
        "src/b.spec.jsx",
        "tests/test_cart.py",
        "pkg/cart_test.go",
        "x/y_test.py",
    ];
    let others = ["src/a.ts", "src/testing.ts", "docs/test.md"];
    for f in tests.iter().chain(&others) {
        p.write(f, FOCUS);
    }
    p.git(&["add", "-A"]);
    let r = p.dt(&args("check-staged", &[]));
    for f in tests {
        r.line(&format!("FAIL staged: focused or skipped test in {f}"));
    }
    for f in others {
        r.lacks(f);
    }
}

#[test]
fn test_titles() {
    let p = project(
        json!({}),
        &[
            ("src/Đơn hàng.test.js", "a"),
            ("gone.test.js", "it('deleted')"),
        ],
    );
    p.write("src/Đơn hàng.test.js", "describe('cart', () => {\n  it('applies 10%', () => {\n  const x = 1;\n  it.each([1, 2])('rounds %d', () => {\n");
    p.write("src/cart.js", "it('not a test file')");
    p.write("tests/test_cart.py", "def test_total():\n");
    p.write("pkg/cart_test.go", "func TestTotal(t *testing.T) {\n");
    p.write("e2e/cart.js", "test('flow', () => {})\n");
    std::fs::remove_file(p.path("gone.test.js")).unwrap();
    p.git(&["add", "-A"]);
    golden("test-titles/added", &p, &["test-titles", "--base", "HEAD"]);
    golden("test-titles/usage", &p, &["test-titles"]);
}

#[test]
fn check_ship() {
    let p = project(json!({}), &[("abc.txt", "old"), ("old.txt", "rename")]);
    golden(
        "check-ship/protected",
        &p,
        &args("check-ship", &["--branch-only"]),
    );
    p.git(&["switch", "-q", "-c", "my-branch"]);
    golden(
        "check-ship/branch name",
        &p,
        &args("check-ship", &["--branch-only"]),
    );
    p.git(&["switch", "-q", "-c", "feat/PROJ-1-demo"]);
    golden("check-ship/clean", &p, &args("check-ship", &[]));
    p.write("abc.txt", "edited");
    p.git(&["mv", "old.txt", "mới tên.txt"]);
    p.write("thư mục/a b.txt", "new");
    golden("check-ship/dirty tree", &p, &args("check-ship", &[]));
    p.write(
        STATE,
        state(json!({"acceptedPreexisting":["abc.txt","mới tên.txt","thư mục/",STATE]})),
    );
    golden("check-ship/accepted changes", &p, &args("check-ship", &[]));
    let known = p.commit("retro note");
    p.commit("PROJ-1: giá");
    p.commit("PROJ-10: different");
    p.commit("Merge branch x");
    p.commit("PROJ-1-extra");
    p.write(STATE, state(json!({"commits":[{"sha":known}]})));
    golden("check-ship/foreign commits", &p, &args("check-ship", &[]));
    p.write(STATE, state(json!({"commits":[{"sha":"deadbeef"}]})));
    golden("check-ship/stale commit", &p, &args("check-ship", &[]));
    p.git(&["switch", "-q", "--detach"]);
    golden(
        "check-ship/detached",
        &p,
        &args("check-ship", &["--branch-only"]),
    );
}

/// Phases 6 and 7 with `one-commit`: record the commit, then amend the state and the retro note into it.
#[test]
fn an_amended_ticket_commit_is_still_the_tickets() {
    let p = project(json!({}), &[("a.txt", "a")]);
    p.git(&["switch", "-q", "-c", "feat/PROJ-1-demo"]);
    p.write("a.txt", "b");
    let old = p.commit("PROJ-1: add a");
    let date = p.git(&["log", "-1", "--format=%aI"]);
    let record = |date: &str| state(json!({"phase":"done","commits":[{"sha":old,"date":date}]}));
    p.write(STATE, record(&date));
    p.write("retro.md", "note");
    p.git(&["add", "-A"]);
    p.git(&["commit", "-q", "--amend", "--no-edit"]);
    let new = p.git(&["rev-parse", "HEAD"]);
    assert_ne!(old, new);
    p.dt(&args("check-ship", &[]))
        .code(0)
        .line("SHIP OK")
        .lacks("WARN tree");
    p.dt(&args("start-run", &["--agent", "codex"]))
        .line(&format!("COMMIT MOVED {old} -> {new}"))
        .lacks("COMMITS STALE");

    // A day alone, or two commits with that author date, identify nothing.
    p.write(STATE, record("2026-01-01"));
    p.dt(&args("check-ship", &[])).code(1).has("not on HEAD");
    p.write(STATE, record(&date));
    p.commit("PROJ-1: second");
    p.dt(&args("check-ship", &[])).code(1).has("not on HEAD");
}

#[test]
fn check_ship_matches_complete_keys() {
    for key in ["PROJ-1", "#45", "login-form", "a.b"] {
        let p = Project::new(
            json!({"git":{"commitFormat":"[<KEY>] <type>: <description>"}}),
            &[("a", "a")],
        );
        let dir = format!(".delivery/{}/state.json", key.to_lowercase());
        p.write(&dir, state(json!({"key":key,"branch":"feat/x"})));
        p.commit("state");
        p.git(&["switch", "-q", "-c", "feat/x"]);
        for subject in [
            format!("[{key}] fix: a"),
            format!("{key}0: another"),
            format!("x{key}: another"),
            format!("{key}-extra"),
        ] {
            p.commit(&subject);
        }
        let r = p.dt(&["check-ship", "--key", key]);
        r.has(&format!("{key}0: another"))
            .has(&format!("x{key}: another"))
            .has(&format!("{key}-extra"));
        r.lacks(&format!("[{key}] fix: a"));
    }
}

/// be-demo retro 7: after a rebase onto the base, the base's new commits counted as not the ticket's.
#[test]
fn check_ship_leaves_out_the_bases_commits_after_a_rebase() {
    let p = Project::new(json!({}), &[("a", "a")]);
    p.write(
        ".delivery/proj-1/state.json",
        state(json!({"key":"PROJ-1","branch":"feat/x"})),
    );
    p.commit("state");
    p.git(&["switch", "-q", "-c", "feat/x"]);
    p.write("b", "b");
    p.commit("PROJ-1: own work");
    p.git(&["update-ref", "refs/remotes/origin/feat/x", "HEAD"]);
    p.git(&["switch", "-q", "main"]);
    p.write("c", "c");
    p.commit("chore: merged meanwhile");
    p.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    p.git(&["switch", "-q", "feat/x"]);
    p.git(&["rebase", "-q", "main"]);
    let ship = ["check-ship", "--key", "PROJ-1"];
    p.dt(&ship)
        .lacks("chore: merged meanwhile")
        .lacks("WARN base");
    // A commit of no ticket made on the branch is still reported.
    p.commit("fix: unrelated");
    p.dt(&ship)
        .code(1)
        .has("not this ticket's: ")
        .has("fix: unrelated");
}

/// A slug key such as `107-shared-store`, whose commits name only the tracker's number.
#[test]
fn a_slug_key_is_found_by_the_id_it_starts_with() {
    let key = "107-shared-store";
    let file = format!(".delivery/{key}/state.json");
    let ship = ["check-ship", "--key", key];
    for format in ["<type>(<scope>): <description>", "<KEY>: <description>"] {
        let p = Project::new(
            json!({"git":{"keyPattern":"\\d+","commitFormat":format}}),
            &[("a", "a")],
        );
        p.git(&["switch", "-q", "-c", "feat/x"]);
        let subject = match format.starts_with("<KEY>") {
            true => "107: share counters",
            false => "feat(auth): share counters (#107)",
        };
        p.write("a", "b");
        let old = p.commit(subject);
        let date = p.git(&["log", "-1", "--format=%aI"]);
        p.write(
            &file,
            state(json!({"key":key,"branch":"feat/x","commits":[{"sha":old,"date":date}]})),
        );
        p.git(&["add", "-A"]);
        p.git(&["commit", "-q", "--amend", "--no-edit"]);
        assert_ne!(old, p.git(&["rev-parse", "HEAD"]));
        p.dt(&ship).code(0).line("SHIP OK");
    }

    let p = Project::new(json!({"git":{"keyPattern":"\\d+"}}), &[("a", "a")]);
    p.git(&["switch", "-q", "-c", "feat/x"]);
    p.write(&file, state(json!({"key":key,"branch":"feat/x"})));
    let own = [
        "feat: a (107)",
        "[107] b",
        "fix: c, see #107",
        "docs: close 107-shared-store",
    ];
    let foreign = [
        "perf: wait 107 ms",
        "feat: d (#1070)",
        "feat: e (#108)",
        "docs: close 107-other",
    ];
    for subject in own.iter().chain(&foreign) {
        p.commit(subject);
    }
    let r = p.dt(&ship);
    r.code(1);
    for subject in own {
        r.lacks(subject);
    }
    for subject in foreign {
        r.has(subject);
    }

    let p = Project::new(json!({"git":{"keyPattern":"[a-z0-9]+"}}), &[("a", "a")]);
    p.git(&["switch", "-q", "-c", "feat/x"]);
    p.write(
        ".delivery/login-form/state.json",
        state(json!({"key":"login-form","branch":"feat/x"})),
    );
    p.commit("login-form: add it");
    p.commit("fix: another login bug");
    p.dt(&["check-ship", "--key", "login-form"])
        .lacks("login-form: add it")
        .has("fix: another login bug");
}

/// be-demo retro 7 (Ticket 89): a slice of only `.json` and `.md` files gave the linter no file to lint, so it failed.
#[test]
fn slice_gate_lints_only_source_files() {
    let p = project(gate_config(), &[]);
    p.write("config/rules.json", "{}");
    p.write("src/discount.js", "edited");
    let gate = |files: &str| p.dt(&args("slice-gate", &["--label", "data", "--files", files]));
    gate("config/rules.json,docs/notes.md")
        .has("SKIP  lint — no source file to lint among these files")
        .lacks("lint config/rules.json");
    gate("config/rules.json,src/discount.js")
        .has("GREEN lint")
        .lacks("SKIP  lint");
    let log = std::fs::read_to_string(
        std::env::temp_dir().join("delivering-tickets/proj-1/data/lint.log"),
    )
    .unwrap();
    assert!(
        log.contains("src/discount.js") && !log.contains("rules.json"),
        "{log}"
    );
}

/// be-demo retro 7 (retro 6 L3): the retro gate was red on the scope of a ticket and its lost test files.
#[test]
fn the_retro_gate_checks_the_retros_own_changes() {
    let p = project(gate_config(), &[]);
    p.write("src/discount.js", "edited");
    let gone = "src/gone.test.js";
    p.write(gone, "test");
    let sha = p.commit("PROJ-1: add a test");
    p.git(&["rm", "-q", gone]);
    p.commit("PROJ-2: remove it");
    p.write(STATE, state(json!({"commits":[{"sha":sha}]})));
    p.write("scripts/check.js", "changed by the retro");
    let r = p.dt(&args("slice-gate", &["--label", "retro"]));
    r.has("GREEN lint").lacks("scope").lacks(gone);
    let log = std::fs::read_to_string(
        std::env::temp_dir().join("delivering-tickets/proj-1/retro/lint.log"),
    )
    .unwrap();
    assert!(
        log.contains("scripts/check.js") && !log.contains("discount"),
        "{log}"
    );
}

fn gate_config() -> Value {
    json!({
        "commands":{"lintFiles":"echo lint {files}","lint":"echo lint-all","typecheck":"echo tsc","testFiles":"echo tests {files}","e2eSpecs":"echo pw {specs}","e2eExclude":"--grep-invert \"{pattern}\""},
        "capabilities":{"e2e":{"enabled":true},"i18n":{"enabled":true,"check":"echo i18n {key} {files}"},"a11y":{"enabled":false,"check":"exit 9"}},
        "projectScripts":[{"name":"format","command":"echo fmt {files}","phase":"code","required":true},{"name":"audit all","command":"echo audit","phase":"verify","required":true},{"name":"seed","command":"exit 9","phase":"code","required":false}]
    })
}
fn gate_log(label: &str, step: &str) -> String {
    let file = std::env::temp_dir().join(format!("delivering-tickets/proj-1/{label}/{step}.log"));
    let log = std::fs::read_to_string(&file).unwrap();
    // The folder outlives the test run: a log left behind would pass for the next run's.
    std::fs::remove_file(&file).unwrap();
    log.replace('\r', "")
}

#[test]
fn slice_gate_for_a_slice() {
    let p = project(gate_config(), &[]);
    p.write(
        STATE,
        state(json!({"acceptedRedTests":[{"id":"TC-A-009"}]})),
    );
    p.write("src/discount.js", "edited");
    let files = format!("src/discount.js,{SPEC_FILE},missing.js");
    golden(
        "slice-gate/slice",
        &p,
        &args(
            "slice-gate",
            &[
                "--label",
                "it-slice",
                "--files",
                &files,
                "--specs",
                "e2e/a.spec.ts",
            ],
        ),
    );
    let q = if cfg!(windows) { "\"" } else { "'" };
    for (step, command) in [
        ("lint", format!("echo lint {q}src/discount.js{q}")),
        ("tests", format!("echo tests {q}src/discount.test.js{q}")),
        (
            "e2e",
            format!("echo pw {q}e2e/a.spec.ts{q} --grep-invert \"TC-A-009\""),
        ),
        (
            "cap_i18n",
            format!("echo i18n PROJ-1 {q}src/discount.js{q}"),
        ),
        ("script_format", format!("echo fmt {q}src/discount.js{q}")),
    ] {
        let log = gate_log("it-slice", step);
        assert!(log.starts_with(&format!("$ {command}\n")), "{step}: {log}");
    }
}

#[test]
fn slice_gate_widens_for_verify_and_final() {
    let mut config = gate_config();
    let p = project(config.clone(), &[]);
    golden(
        "slice-gate/final",
        &p,
        &args("slice-gate", &["--label", "final", "--trace-no-real"]),
    );
    assert!(gate_log("final", "lint").starts_with("$ echo lint-all\n"));
    config["capabilities"]["related-tests"] = json!({"enabled":true,"tool":"echo related {files}"});
    config["capabilities"]["scoped-typecheck"] =
        json!({"enabled":true,"tool":"echo scoped {files}"});
    let p = project(config, &[]);
    golden(
        "slice-gate/verify",
        &p,
        &args(
            "slice-gate",
            &["--label", "verify", "--files", "src/discount.js", "--trace"],
        ),
    );
    assert!(gate_log("verify-partial", "tests").starts_with("$ echo related "));
    assert!(gate_log("verify-partial", "typecheck").starts_with("$ echo scoped "));
}

#[test]
fn slice_gate_picks_the_test_of_each_file() {
    let p = project(json!({"commands":{"testFiles":"echo {files}"}}), &[]);
    for f in [
        "src/a.ts",
        "src/b.ts",
        "app/cart.py",
        "pkg/c.go",
        "lib/d.ts",
        "src/b.spec.ts",
        "src/a.test.ts",
        "tests/test_cart.py",
        "pkg/c_test.go",
        "lib/__tests__/d.ts",
    ] {
        p.write(f, "x");
    }
    p.dt(&args(
        "slice-gate",
        &[
            "--label",
            "it-pick",
            "--files",
            "src/a.ts,src/b.ts,app/cart.py,pkg/c.go,lib/d.ts,src/cart.test.js,src/gone.test.ts",
        ],
    ));
    let log = gate_log("it-pick", "tests");
    let q = if cfg!(windows) { '"' } else { '\'' };
    let want = [
        "lib/__tests__/d.ts",
        "pkg/c_test.go",
        "src/a.test.ts",
        "src/b.spec.ts",
        "src/cart.test.js",
        "tests/test_cart.py",
    ]
    .map(|f| format!("{q}{f}{q}"))
    .join(" ");
    assert!(log.starts_with(&format!("$ echo {want}\n")), "{log}");
}

#[test]
fn slice_gate_without_commands_and_with_a_red_test() {
    let p = project(json!({}), &[]);
    p.write("src/discount.js", "edited");
    golden(
        "slice-gate/nothing configured",
        &p,
        &args(
            "slice-gate",
            &["--label", "it-none", "--files", "src/discount.js"],
        ),
    );
    golden("slice-gate/usage", &p, &args("slice-gate", &[]));
    p.write(
        "delivery.config.json",
        r#"{"commands":{"testFiles":"echo fine&& echo Error: boom&& echo Expected 1&& exit 1"}}"#,
    );
    golden(
        "slice-gate/red",
        &p,
        &args(
            "slice-gate",
            &["--label", "it-red", "--files", "src/discount.js"],
        ),
    );
    p.write("src/stray.js", "x");
    golden(
        "slice-gate/red scope",
        &p,
        &args(
            "slice-gate",
            &["--label", "it-scope", "--files", "README.md"],
        ),
    );
}

/// An API project: specs run with Vitest, and capability `e2e` (browser evidence) is off.
#[test]
fn slice_gate_runs_the_specs_without_capability_e2e() {
    let p = project(
        json!({"commands":{"e2eSpecs":"echo api {specs}&& exit 1"},"capabilities":{"e2e":{"enabled":false}}}),
        &[],
    );
    let run = ["--label", "it-api", "--specs", "test/a.e2e-spec.ts"];
    p.dt(&args("slice-gate", &run))
        .code(1)
        .has("RED   e2e")
        .line("GATE RED");
    assert!(gate_log("it-api", "e2e").contains("test/a.e2e-spec.ts"));
    p.write("delivery.config.json", "{}");
    p.dt(&args("slice-gate", &run))
        .code(1)
        .line("NOT_RUN e2e — commands.e2eSpecs is not configured");
}

#[test]
fn slice_gate_is_red_when_a_named_test_cannot_run() {
    let p = project(json!({"commands":{"testFiles":"echo {files}"}}), &[]);
    let run = |label: &'static str, files: &'static str| {
        p.dt(&args("slice-gate", &["--label", label, "--files", files]))
    };
    run("it-typo", "src/discount.js,src/discuont.test.js")
        .code(1)
        .line("RED   tests — test files not found: src/discuont.test.js")
        .has("GREEN tests");
    assert!(gate_log("it-typo", "tests").contains("src/discount.test.js"));
    // A test the ticket deletes, before and after the commit, is a change and not a wrong path.
    std::fs::remove_file(p.path("src/cart.test.js")).unwrap();
    run("it-deleted", "src/cart.test.js").has("SKIP  tests — no test selected");
    p.commit("PROJ-1: drop the cart test");
    run("it-deleted", "src/cart.test.js").has("SKIP  tests — no test selected");

    p.write("delivery.config.json", "{}");
    run("it-none", "src/discount.test.js")
        .code(1)
        .has("RED   tests — commands.testFiles is not configured")
        .has("src/discount.test.js");
    p.dt(&args(
        "slice-gate",
        &[
            "--label",
            "it-spec",
            "--files",
            "src/discount.test.js",
            "--specs",
            "src/discount.test.js",
        ],
    ))
    .lacks("RED   tests");
}

#[test]
fn slice_gate_stops_a_command_at_its_time_limit() {
    let wait = if cfg!(windows) {
        "ping -n 6 127.0.0.1 >nul"
    } else {
        "exec sleep 5"
    };
    let p = project(
        json!({"commands":{"lintFiles":wait},"gate":{"timeoutMs":300}}),
        &[],
    );
    p.dt(&args(
        "slice-gate",
        &["--label", "it-slow", "--files", "src/discount.js"],
    ))
    .code(1)
    .has("RED   lint");
    assert!(gate_log("it-slow", "lint").ends_with("Command timed out"));
}

#[test]
fn a_gate_without_files_still_tests_what_the_ticket_committed() {
    let p = project(
        json!({"commands":{"testFiles":"echo FAIL {files}&& exit 1"}}),
        &[],
    );
    p.write("src/discount.js", "edited");
    let sha = p.commit("PROJ-1: WIP");
    p.write(STATE, state(json!({"commits":[{"sha":sha,"note":"WIP"}]})));
    p.dt(&args("slice-gate", &["--label", "it-wip"]))
        .code(1)
        .has("RED   tests")
        .has("src/discount.test.js");
}

#[test]
fn verify_names_the_e2e_specs_it_was_not_given() {
    let p = project(gate_config(), &[]);
    p.write("e2e/a.spec.ts", "x");
    p.write("e2e/b.spec.ts", "x");
    p.write("e2e/helpers.ts", "x");
    // Its own temporary folder: another test reads the logs of the label "verify".
    let tmp = p.path(".git").display().to_string();
    let env = [("TEMP", &tmp[..]), ("TMP", &tmp), ("TMPDIR", &tmp)];
    let gate = |label: &str, specs: &[&str]| {
        let rest = [&["--label", label], specs].concat();
        p.dt_env(&args("slice-gate", &rest), &env)
    };
    let note = "SKIP  e2e — changed specs not run, pass them with --specs: ";
    for label in ["verify", "review-r1"] {
        gate(label, &[]).line(&format!("{note}e2e/a.spec.ts, e2e/b.spec.ts"));
    }
    gate("verify", &["--specs", "e2e/a.spec.ts"])
        .has("GREEN e2e")
        .line(&format!("{note}e2e/b.spec.ts"));
    gate("verify", &["--specs", "e2e/a.spec.ts,e2e/b.spec.ts"]).lacks(note);
    gate("it-slice-specs", &[]).lacks(note);
}

#[test]
fn verify_is_red_for_a_planned_e2e_spec_it_was_not_given() {
    let plan = "## 2. Tests per AC\n\n| AC | Unit / component | E2E | Visual | Real API |\n| --- | --- | --- | --- | --- |\n| AC01 | — | TC-A-001 | TC-A-002 | TC-A-003 |\n";
    let mut config = gate_config();
    config["capabilities"]["e2e"]["enabled"] = json!(false);
    let p = project(config, &[("docs/tickets/PROJ-1/PROJ-1-plan.md", plan)]);
    p.write("e2e/shown.spec.ts", "test('TC-A-001: total')");
    p.write("e2e/visual.spec.ts", "test('TC-A-002: layout')");
    p.write("e2e/real.spec.ts", "test('TC-A-003: live')");
    p.write("e2e/other.spec.ts", "test('TC-A-0010: not planned')");
    let tmp = p.path(".git").display().to_string();
    let env = [("TEMP", &tmp[..]), ("TMP", &tmp), ("TMPDIR", &tmp)];
    let gate = |specs: &[&str]| {
        let rest = [&["--label", "verify"], specs].concat();
        p.dt_env(&args("slice-gate", &rest), &env)
    };
    let red = "RED   e2e — changed specs the plan lists for E2E or Visual were not run, pass them with --specs: ";
    gate(&[])
        .code(1)
        .line(&format!("{red}e2e/shown.spec.ts, e2e/visual.spec.ts"))
        .line("SKIP  e2e — changed specs not run, pass them with --specs: e2e/other.spec.ts")
        .lacks("real.spec.ts");
    gate(&["--specs", "e2e/shown.spec.ts,e2e/visual.spec.ts"])
        .has("GREEN e2e")
        .lacks(red);
    // A path written another way names the same spec.
    gate(&["--specs", "./e2e/shown.spec.ts,e2e\\visual.spec.ts"])
        .has("GREEN e2e")
        .lacks(red);
    // Without a readable spec the specs cannot be sorted: red, not a quiet SKIP.
    std::fs::remove_file(p.path("docs/tickets/PROJ-1/PROJ-1-spec.md")).unwrap();
    gate(&[])
        .code(1)
        .has("RED   e2e — cannot read the plan to sort the changed specs not given with --specs (");
    // Missing runner configuration cannot waive a planned spec.
    let p2 = project(
        json!({"commands":{"testFiles":"echo t {files}"}}),
        &[("docs/tickets/PROJ-1/PROJ-1-plan.md", plan)],
    );
    p2.write("e2e/shown.spec.ts", "test('TC-A-001: total')");
    p2.dt_env(&args("slice-gate", &["--label", "verify"]), &env)
        .code(1)
        .has(red);
}

#[test]
fn an_accepted_red_unit_test_is_left_out_of_the_gate() {
    let accepted = |id: &str| state(json!({"acceptedRedTests":[{"id":id}]}));
    let gate = ["--label", "it-accepted", "--files", "src/discount.js"];
    let mut config = json!({"commands":{"testFiles":"echo unit {files}","testExclude":"-t \"^(?!.*({pattern}))\""}});
    let p = project(config.clone(), &[]);
    p.write("src/discount.test.js", "import './discount'");
    p.write(STATE, accepted("old rounding"));
    p.dt(&args("slice-gate", &gate)).code(0);
    let log = gate_log("it-accepted", "tests");
    assert!(
        log.lines()
            .next()
            .unwrap()
            .ends_with(" -t \"^(?!.*(old rounding))\""),
        "{log}"
    );

    // The skill's own selector runs commands.testFiles itself, so it gets the titles.
    config["capabilities"] =
        json!({"related-tests":{"enabled":true,"tool":"{dt} related-tests --run {files}"}});
    p.write("delivery.config.json", pretty(&config));
    p.dt(&args("slice-gate", &gate)).code(0);
    let log = gate_log("it-accepted", "tests");
    let ran = log.lines().find(|l| l.starts_with("unit ")).expect(&log);
    assert!(ran.contains("(old rounding)"), "{log}");

    config["capabilities"] = json!({});
    config["commands"]["testExclude"] = json!("");
    p.write("delivery.config.json", pretty(&config));
    p.dt(&args("slice-gate", &gate))
        .has("SKIP  accepted red tests — commands.testExclude is not configured");
    p.write(STATE, accepted("TC-A-001"));
    p.dt(&args("slice-gate", &gate)).lacks("testExclude");
    // An id no option takes never reaches a shell: the gate runs.
    p.write(STATE, accepted("can't pay $5"));
    p.dt(&args("slice-gate", &gate))
        .code(0)
        .has("SKIP  accepted red tests");
    config["commands"]["testExclude"] = json!("-t \"^(?!.*({pattern}))\"");
    p.write("delivery.config.json", pretty(&config));
    for id in ["costs $5", "a|b"] {
        p.write(STATE, accepted(id));
        p.dt(&args("slice-gate", &gate))
            .code(2)
            .has("acceptedRedTests: cannot safely pass");
    }
    // A title is matched literally, not as a regular expression.
    p.write(STATE, accepted("total (rounded) can't drift"));
    p.dt(&args("slice-gate", &gate)).code(0);
    let log = gate_log("it-accepted", "tests");
    assert!(
        log.lines()
            .next()
            .unwrap()
            .ends_with(r#" -t "^(?!.*(total \(rounded\) can't drift))""#),
        "{log}"
    );
}

#[test]
fn pytest_gets_the_accepted_ids_joined_with_or() {
    let config = json!({"commands":{"testFiles":"echo unit {files}","testExclude":"-k \"not ({patternOr})\""}});
    let p = project(config, &[]);
    p.write("src/discount.test.js", "import './discount'");
    p.write(
        STATE,
        state(json!({"acceptedRedTests":[{"id":"TC_A_001"},{"id":"old_rounding"}]})),
    );
    let gate = ["--label", "it-pytest", "--files", "src/discount.js"];
    p.dt(&args("slice-gate", &gate)).code(0);
    let log = gate_log("it-pytest", "tests");
    assert!(
        log.lines()
            .next()
            .unwrap()
            .ends_with(" -k \"not (TC_A_001 or old_rounding)\""),
        "{log}"
    );
    // pytest -k takes names, not titles with spaces.
    p.write(
        STATE,
        state(json!({"acceptedRedTests":[{"id":"old rounding"}]})),
    );
    p.dt(&args("slice-gate", &gate))
        .code(2)
        .has("cannot go into a pytest -k expression");
}

#[test]
fn the_exclusion_goes_where_the_project_puts_it() {
    let accepted = state(json!({"acceptedRedTests":[{"id":"old rounding"}]}));
    let gate = ["--label", "it-placed", "--files", "src/discount.js"];
    let mut config = json!({"commands":{"testFiles":"echo unit {exclude} {files}","testExclude":"-t \"^(?!.*({pattern}))\""}});
    let p = project(config.clone(), &[]);
    p.write("src/discount.test.js", "import './discount'");
    p.write(STATE, &accepted);
    p.dt(&args("slice-gate", &gate)).code(0);
    let first = gate_log("it-placed", "tests")
        .lines()
        .next()
        .unwrap()
        .to_string();
    assert!(
        first.starts_with("$ echo unit -t \"^(?!.*(old rounding))\" ")
            && first.contains("discount.test.js"),
        "{first}"
    );

    // Nothing accepted: the placeholder goes away.
    p.write(STATE, state(json!({})));
    p.dt(&args("slice-gate", &gate)).code(0);
    let first = gate_log("it-placed", "tests")
        .lines()
        .next()
        .unwrap()
        .to_string();
    assert!(
        !first.contains("{exclude}") && !first.contains("-t"),
        "{first}"
    );

    // Go names a subtest with _ for each space.
    config["commands"] =
        json!({"testFiles":"echo unit {files}","testExclude":"-skip \"{patternGo}\""});
    p.write("delivery.config.json", pretty(&config));
    p.write(STATE, &accepted);
    p.dt(&args("slice-gate", &gate)).code(0);
    let log = gate_log("it-placed", "tests");
    assert!(
        log.lines()
            .next()
            .unwrap()
            .ends_with(" -skip \"old_rounding\""),
        "{log}"
    );

    // The skill's own selector is found however the project spaces it.
    config["commands"]["testExclude"] = json!("-t \"^(?!.*({pattern}))\"");
    config["capabilities"] =
        json!({"related-tests":{"enabled":true,"tool":"{dt}   related-tests --run {files}"}});
    p.write("delivery.config.json", pretty(&config));
    p.dt(&args("slice-gate", &gate)).code(0);
    let log = gate_log("it-placed", "tests");
    assert!(
        log.contains("--exclude") && log.contains("(old rounding)"),
        "{log}"
    );
}

#[test]
fn related_tests_checks_the_ids_it_is_given() {
    let config = json!({"commands":{"testFiles":"echo RAN {files}","testExclude":"-t \"^(?!.*({pattern}))\""}});
    let p = project(config, &[]);
    p.write("src/discount.test.js", "import './discount'");
    p.dt(&[
        "related-tests",
        "--run",
        "--exclude",
        "x\"; echo broke; \"",
        "src/discount.js",
    ])
    .code(2)
    .has("cannot safely pass")
    .lacks("RAN");
    p.dt(&[
        "related-tests",
        "--run",
        "--exclude",
        "old (rounding)|TC-A-001",
        "src/discount.js",
    ])
    .code(0)
    .has(r#"(?!.*(old \(rounding\)|TC-A-001))"#);
}

/// The Python that has pytest: `DT_TEST_PYTHON` (CI sets it, so a broken install fails the test), else `python` or
/// `python3`; without one the test says it was skipped.
fn pytest() -> Option<String> {
    let works = |python: &String| {
        std::process::Command::new(python)
            .args(["-m", "pytest", "--version"])
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if let Ok(python) = std::env::var("DT_TEST_PYTHON") {
        assert!(works(&python), "DT_TEST_PYTHON={python} has no pytest");
        return Some(python);
    }
    ["python", "python3"]
        .map(String::from)
        .into_iter()
        .find(works)
}

#[test]
fn a_real_pytest_run_leaves_out_the_accepted_red_test() {
    let Some(python) = pytest() else {
        eprintln!("SKIPPED: no Python with pytest (set DT_TEST_PYTHON)");
        return;
    };
    let python = python.replace('\\', "/");
    let config = json!({
        "commands":{"testFiles":format!("\"{python}\" -m pytest -q -p no:cacheprovider {{files}}"),"testExclude":"-k \"not ({patternOr})\""}
    });
    let p = project(config, &[]);
    p.write(
        "tests/test_cart.py",
        "def test_TC_A_001_rounding():\n    assert False\n\ndef test_TC_A_002_total():\n    assert True\n",
    );
    let gate = ["--label", "it-real-pytest", "--files", "tests/test_cart.py"];
    // The fixture plan does not list this file, so scope stays red: only the tests step is asserted.
    p.dt(&args("slice-gate", &gate)).has("RED   tests");
    p.write(
        STATE,
        state(json!({"acceptedRedTests":[{"id":"TC_A_001"}]})),
    );
    p.dt(&args("slice-gate", &gate)).has("GREEN tests");
    let log = gate_log("it-real-pytest", "tests");
    assert!(log.contains("1 passed, 1 deselected"), "{log}");
}

#[test]
fn a_blocker_the_user_decided_on_needs_no_pass_evidence() {
    let p = project(json!({}), &[]);
    p.write(
        "evidence/PROJ-1/INDEX.md",
        "| AC | Test | Kind | Result |\n| --- | --- | --- | --- |\n| AC01 | a | unit | PASS |\n",
    );
    for (decision, code) in [("continue", 0), ("wip-commit", 0), ("wait", 1)] {
        p.write(
            STATE,
            state(json!({"phase":"review","blocked":[{"ac":"AC02","decision":decision}]})),
        );
        p.dt(&args("check-ac-trace", &[])).code(code);
    }
}

#[test]
fn check_ac_trace_finds_a_new_test_by_its_file_name() {
    let spec = SPEC.replace("`src/discount.test.js`", "`nested.test.js`");
    let p = project(json!({}), &[(SPEC_FILE, &spec)]);
    p.dt(&args("check-ac-trace", &[]))
        .code(1)
        .has("test file nested.test.js does not exist");
    p.write("src/deep/nested.test.js", "new, never added to git");
    p.dt(&args("check-ac-trace", &[])).code(0);
}

#[test]
fn a_bug_line_fixed_on_base_needs_no_test() {
    let owner = "fixed on base";
    for file in ["templates/spec.md", "phases/1-bug.md"] {
        let text = std::fs::read_to_string(skill().join(file)).unwrap();
        assert!(text.contains(&format!("{owner} (`<sha>`)")), "{file}");
    }
    let spec = SPEC
        .replace("| local |", &format!("| {owner} (`abc1234`) |"))
        .replace("`src/discount.test.js`: 10% over 100", "—");
    let p = project(json!({}), &[(SPEC_FILE, &spec)]);
    p.dt(&args("check-ac-trace", &[])).code(0);
}

#[test]
fn token_shapes_of_each_service_are_caught() {
    let p = project(json!({}), &[]);
    let body = "Abcdefghij1234567890";
    for prefix in [
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "ghr_",
        "github_pat_",
        "glpat-",
        "xoxb-123456789012-",
        "xoxp-123456789012-",
    ] {
        p.write(
            STATE,
            state(json!({"notes":{"n":format!("found {prefix}{body}")}})),
        );
        p.git(&["add", "-A"]);
        p.dt(&args("check-state", &[]))
            .code(1)
            .has("token-shaped value");
        p.dt(&args("check-staged", &[]))
            .code(1)
            .has("token-shaped text");
    }
    for text in [
        "glpat-short",
        "the xoxb- prefix",
        "myghp_",
        "xoxo-see-you-at-the-party-tonight",
    ] {
        p.write(STATE, state(json!({"notes":{"n":text}})));
        p.dt(&args("check-state", &[])).code(0);
    }
}

/// Section 4 of a finished two-axis review, with `gaps` as subsection 4.6.
fn code_review(gaps: &str) -> String {
    format!(
        "## 4. Code review\n\n| | |\n| --- | --- |\n| Base | `abc1234` |\n\
        | Diffs | review-standards.diff 40 lines |\n| Mode | parallel |\n\
        | Standards sources | docs/standards.md |\n| Spec inputs | spec, plan |\n\
        | Mechanical checks | check-scope OK |\n| Rounds | 1: fixed a test name |\n\n\
        ### 4.6 Review gaps\n\n{gaps}"
    )
}
/// The ticket passed its review: both logs and a report whose ACs all pass.
fn reviewed(p: &Project) {
    p.write(".delivery/proj-1/logs/review-standards.md", "standards");
    p.write(".delivery/proj-1/logs/review-spec.md", "spec");
    let acs = ["AC01", "AC02"]
        .map(|id| json!({"id":id,"traits":["business-rule"],"layers":["unit"],"cases":["total"]}));
    p.write(DESIGN, pretty(&json!({"acs":acs})));
    p.write(
        REPORT_FILE,
        REPORT
            .replace(
                "| AC02 | total | — | — | ⏸ blocked | — |",
                "| AC02 | total | b.test.js | — | ✅ | `evidence/PROJ-1/INDEX.md` |",
            )
            .replace("## 4. Code review\n\nNone.", &code_review("None.")),
    );
}
fn full_verify(p: &Project) -> Run {
    let tmp = p.path(".git").display().to_string();
    p.dt_env(
        &args("slice-gate", &["--label", "verify"]),
        &[("TMP", &tmp), ("TEMP", &tmp), ("TMPDIR", &tmp)],
    )
}

#[test]
fn verification_distinguishes_missing_required_checks_and_irrelevant_changes() {
    let p = project(
        json!({"gate":{"verification":[{"pattern":"^src/","check":"typecheck"}]}}),
        &[],
    );
    p.write("src/discount.js", "new");
    p.dt(&args("verification-plan", &[]))
        .code(0)
        .has("typecheck")
        .has("tests");
    full_verify(&p)
        .code(1)
        .has("NOT_RUN tests")
        .has("NOT_RUN typecheck")
        .lacks("GATE GREEN");
    p.dt(&args("check-verification", &[])).code(1);
    p.write("delivery.config.json",pretty(&json!({"commands":{"testFiles":"echo fine","typecheck":"echo ok"},"gate":{"verification":[{"pattern":"^src/","check":"typecheck"}]}})));
    full_verify(&p).code(0).has("GATE GREEN");
    p.dt(&args("check-verification", &[])).code(0);
    let v = p.json(".delivery/proj-1/verification.json");
    assert_eq!(v["checks"][0]["exitCode"], 0);
    assert_eq!(v["checks"][0]["status"], "PASS");
    p.write("src/discount.js", "newer");
    p.dt(&args("check-verification", &[])).code(1).has("STALE");
    p.write("src/discount.js", "a");
    full_verify(&p).code(0).has("N/A");
}

/// fashion-store-cms retro 2: a result note written in the ticket's own file after verify made it stale on four tickets.
#[test]
fn verification_leaves_the_tickets_own_file_out() {
    let p = project(json!({"commands":{"testFiles":"echo fine"}}), &[]);
    p.write(
        STATE,
        state(json!({"sources":{"ticket":{"kind":"markdown","ref":"./docs/tasks/1-demo.md"}}})),
    );
    p.write("docs/tasks/1-demo.md", "status: in-progress");
    p.write("src/discount.js", "new");
    full_verify(&p).code(0).has("GATE GREEN");
    p.dt(&args("check-verification", &[])).code(0);
    p.write(
        "docs/tasks/1-demo.md",
        "status: in-progress\n\n## Comments\n\n- verified",
    );
    p.dt(&args("check-verification", &[])).code(0);
    p.write("docs/tasks/2-other.md", "another ticket");
    p.dt(&args("check-verification", &[])).code(1).has("STALE");
}

#[test]
fn publication_rechecks_the_actual_commit_after_hooks() {
    let p = project(json!({"commands":{"testFiles":"echo green"}}), &[]);
    p.git(&["switch", "-c", "feat/PROJ-1-demo"]);
    p.write(
        STATE,
        state(json!({"phase":"g2","slices":[{"id":"S1","status":"done"}]})),
    );
    p.write("src/discount.js", "reviewed");
    full_verify(&p).code(0);
    reviewed(&p);
    let step = |to: &str, extra: &[&str]| {
        p.dt(&args(
            "transition-state",
            &[&["--to", to, "--next", "n", "--reason", "r"][..], extra].concat(),
        ))
    };
    step("ship", &["--gate", "g2"]).code(0);
    p.write("src/discount.js", "changed by hook");
    let sha = p.commit("PROJ-1: update discount");
    p.dt(&args(
        "set-state",
        &["--push", &format!("commits={}", json!({"sha":sha}))],
    ))
    .code(0);
    step("publish", &[]).code(1).has("STALE");
    step("code", &["--repair", "S1"]).code(0);
    assert!(p.json(STATE)["gates"]["g2"].is_null());
    step("verify", &[]).code(1);
    p.dt(&args("set-state", &["--set", "slices.S1.status=done"]))
        .code(0);
    step("verify", &[]).code(0);
    full_verify(&p).code(0);
    step("review", &[]).code(0);
    step("g2", &[])
        .code(1)
        .has("predates the last return to code");
    reviewed(&p);
    step("g2", &[]).code(0);
    step("ship", &["--gate", "g2"]).code(0);
    let sha = p.commit("PROJ-1: refresh evidence");
    p.dt(&args(
        "set-state",
        &["--push", &format!("commits={}", json!({"sha":sha}))],
    ))
    .code(0);
    step("publish", &[]).code(0);
}

#[test]
fn verification_rule_runs_optional_project_script_only_when_paths_match() {
    let cfg = json!({
        "commands":{"testFiles":"echo fine"},
        "projectScripts":[
            {"name":"tooling","command":"echo tooling-ran","phase":"verify","required":false},
            {"name":"seed","command":"echo seeded","phase":"reference","destructive":true}
        ],
        "gate":{"verification":[
            {"pattern":"^scripts/","check":"script:tooling"},
            {"pattern":"^db/","check":"script:seed"}
        ]}
    });
    let p = project(cfg, &[]);
    p.write("src/discount.js", "new");
    p.dt(&args("verification-plan", &[]))
        .code(0)
        .lacks("script:tooling")
        .lacks("script:seed");
    p.write("scripts/build.js", "new");
    p.dt(&args("verification-plan", &[]))
        .code(0)
        .has("RUN script:tooling")
        .lacks("NOT_RUN script:tooling");
    full_verify(&p)
        .has("GREEN script:tooling")
        .lacks("NOT_RUN script:tooling");
    p.write("db/seed.sql", "new");
    full_verify(&p)
        .code(1)
        .has("NOT_RUN script:seed")
        .lacks("GATE GREEN");
}

#[test]
fn verification_rejects_stale_ship_and_records_failed_command_exit() {
    let p = project(json!({"commands":{"testFiles":"exit 7"}}), &[]);
    reviewed(&p);
    p.write("src/discount.js", "changed");
    p.write(
        STATE,
        state(json!({"phase":"g2","slices":[{"id":"S1","status":"done"}]})),
    );
    let ship = || {
        p.dt(&args(
            "transition-state",
            &[
                "--to", "ship", "--gate", "g2", "--next", "commit", "--reason", "approved",
            ],
        ))
    };
    ship().code(1).has("NOT_RUN");
    let gate = || full_verify(&p);
    gate().code(1);
    assert_eq!(
        p.json(".delivery/proj-1/verification.json")["checks"][0]["exitCode"],
        7
    );
    ship().code(1).has("incomplete");
    p.write(
        "delivery.config.json",
        r#"{"commands":{"testFiles":"echo success"}}"#,
    );
    gate().code(0);
    p.write("src/discount.js", "newer");
    ship().code(1).has("STALE");
    gate().code(0);
    ship().code(0);
    p.dt(&args(
        "transition-state",
        &[
            "--to",
            "code",
            "--next",
            "reverify",
            "--reason",
            "changed before commit",
        ],
    ))
    .code(0);
    assert!(p.json(STATE)["gates"]["g2"].is_null());
}

#[test]
fn verification_keeps_full_evidence_separate_and_detects_missing_summary() {
    let p = project(json!({"commands":{"testFiles":"echo success"}}), &[]);
    p.write("src/discount.js", "new");
    full_verify(&p).code(0);
    let summary = ".delivery/proj-1/logs/gate/verify/summary.md";
    let before = p.read(summary);
    let tmp = p.path(".git").display().to_string();
    p.dt_env(
        &args("slice-gate", &["--label", "verify", "--files", "README.md"]),
        &[("TMP", &tmp), ("TEMP", &tmp), ("TMPDIR", &tmp)],
    )
    .code(0);
    assert_eq!(p.read(summary), before);
    std::fs::remove_file(p.path(summary)).unwrap();
    p.dt(&args("check-verification", &[]))
        .code(1)
        .has("summary");
}

#[test]
fn verification_runs_full_trace_even_without_flags() {
    let p = project(json!({}), &[]);
    std::fs::remove_file(p.path(SPEC_FILE)).unwrap();
    full_verify(&p).code(1).has("RED   ac-trace");
    p.dt(&args("check-verification", &[])).code(1);
}

#[test]
fn verification_requires_actual_related_tests() {
    let p = project(
        json!({"commands":{"testFiles":"echo ran"},"capabilities":{"related-tests":{"enabled":true,"tool":"{dt} related-tests --run {files}","fallbackDepth":0}},"gate":{"verification":[{"pattern":"^src/","check":"tests"}]}}),
        &[],
    );
    p.write("src/discount.js", "new");
    full_verify(&p).code(1).has("NOT_RUN tests");
    p.dt(&args("check-verification", &[])).code(1);
}

#[test]
fn verification_invalid_plan_preserves_last_record() {
    let p = project(json!({}), &[]);
    full_verify(&p).code(0);
    let file = ".delivery/proj-1/verification.json";
    let before = p.read(file);
    p.write(
        "delivery.config.json",
        r#"{"gate":{"verification":[{"pattern":"[","check":"tests"}]}}"#,
    );
    full_verify(&p).code(2).has("gate.verification");
    assert_eq!(p.read(file), before);
    if cfg!(windows) {
        p.write("delivery.config.json", "{}");
        p.write("bad%.rs", "x");
        full_verify(&p).code(2).has("filename");
        assert_eq!(p.read(file), before);
    }
}

/// Ticket retros are committed with any ticket: scope lets them through, the rest of the retro
/// folder stays unplanned, and the staged scan reads them for tokens.
#[test]
fn ticket_retros_are_plumbing_and_scanned() {
    let p = project(json!({"paths":{"retro":"docs\\retro/"}}), &[]);
    p.write("docs/retro/tickets/2026-12-23-PROJ-1.md", "# Ticket retro");
    p.write("docs/retro/INDEX.md", "index");
    p.dt(&args("check-scope", &[]))
        .code(1)
        .lacks("docs/retro/tickets/")
        .has("unplanned file docs/retro/INDEX.md");
    p.write(
        "docs/retro/tickets/2026-12-23-PROJ-1.md",
        "token ghp_Abcdefghij1234567890",
    );
    p.git(&["add", "-A"]);
    p.dt(&args("check-staged", &[]))
        .code(1)
        .has("token-shaped text in docs/retro/tickets/2026-12-23-PROJ-1.md");
}

#[test]
fn retro_file_lives_in_the_ticket_retros() {
    let p = project(json!({}), &[]);
    for wrong in [
        "docs/delivery/retro/x.md",
        "docs/delivery/retro/tickets/x.txt",
        "docs/tickets/PROJ-1/PROJ-1-spec.md",
        "docs/delivery/retro/tickets/../INDEX.md",
    ] {
        p.write(STATE, state(json!({ "retroFile": wrong })));
        p.dt(&args("check-state", &[]))
            .code(1)
            .has("retroFile must be a .md file under docs/delivery/retro/tickets/");
        p.write(STATE, state(json!({})));
        p.dt(&args(
            "set-state",
            &["--set", &format!("retroFile={wrong}")],
        ))
        .code(1)
        .has("retroFile");
    }
    for right in [
        "docs/delivery/retro/tickets/2026-12-23-PROJ-1.md",
        "docs/delivery/retro/tickets/2026-12-23+PROJ-1+PROJ-2/PROJ-1.md",
        ".\\docs\\delivery\\retro\\tickets\\2026-12-23-PROJ-1.md",
    ] {
        p.write(STATE, state(json!({ "retroFile": right })));
        p.dt(&args("check-state", &[])).code(0).lacks("retroFile");
    }
}

/// A ticket that changed code ships only with fresh reports of both review axes, a section 4 that
/// says how the review ran, and the user's decision on each review gap that touches an AC.
#[test]
fn report_needs_the_code_review() {
    let slices = json!({"slices":[{"id":"S1","acs":["AC01"],"dependsOn":[],"status":"done"}],
        "blocked":[{"ac":"AC02","summary":"s","since":"2026-01-01","request":"r","recheck":"c","decision":"continue","resumePhase":"verify"}]});
    let p = project(
        json!({}),
        &[(REPORT_FILE, REPORT), (STATE, &state(slices.clone()))],
    );
    p.dt(&args("check-report", &[]))
        .code(1)
        .has("section 4: .delivery/proj-1/logs/review-standards.md is missing")
        .has("section 4: .delivery/proj-1/logs/review-spec.md is missing")
        .has("section 4: \"How it ran\" needs its Base row")
        .has("section 4: \"How it ran\" needs its Rounds row")
        .has("section 4: subsection 4.6 Review gaps is missing");
    p.write(".delivery/proj-1/logs/review-standards.md", "ok");
    p.write(".delivery/proj-1/logs/review-spec.md", "ok");
    let with = |section: String| REPORT.replace("## 4. Code review\n\nNone.", &section);
    p.write(REPORT_FILE, with(code_review("None.")));
    p.dt(&args("check-report", &[])).code(0);
    p.write(
        REPORT_FILE,
        with(code_review(
            "<one row per gap, or a line saying there is none>",
        )),
    );
    p.dt(&args("check-report", &[]))
        .code(1)
        .has("template placeholder");

    // A gap on an AC is listed during review and needs the user's decision from G2 on.
    let gap =
        "| # | Gap | Touches | Recommendation | Decision |\n| --- | --- | --- | --- | --- |\n\
        | 1 | AC01 assertion unverified | AC01 | add a test | {decision} |\n\
        | 2 | naming smell | none | rename later | not asked: style only |";
    p.write(
        REPORT_FILE,
        with(code_review(&gap.replace("{decision}", "—"))),
    );
    p.dt(&args("check-report", &[])).code(0);
    let mut at_g2 = slices.clone();
    at_g2["phase"] = json!("g2");
    p.write(STATE, state(at_g2.clone()));
    p.dt(&args("check-report", &[]))
        .code(1)
        .has("section 4.6: gap 1 touches AC01 and needs the user's decision")
        .lacks("gap 2");
    p.write(
        REPORT_FILE,
        with(code_review(
            &gap.replace("{decision}", "not asked: no time"),
        )),
    );
    p.dt(&args("check-report", &[])).code(1).has("gap 1");
    p.write(
        REPORT_FILE,
        with(code_review(
            &gap.replace("{decision}", "user, 2026-12-23: accept"),
        )),
    );
    p.dt(&args("check-report", &[])).code(0);

    // Logs written before the last return to code describe an older diff.
    at_g2["transitions"] = json!([{"from":"publish","to":"code","at":"2999-01-01T00:00:00.000Z"}]);
    p.write(STATE, state(at_g2));
    p.dt(&args("check-report", &[]))
        .code(1)
        .has("review-standards.md predates the last return to code");
}

/// The move to ship runs the report check itself, so an agent that skips it cannot ship.
#[test]
fn ship_needs_the_reported_review() {
    let p = project(json!({"commands":{"testFiles":"echo green"}}), &[]);
    p.write(
        STATE,
        state(json!({"phase":"g2","slices":[{"id":"S1","status":"done"}]})),
    );
    p.write("src/discount.js", "reviewed");
    full_verify(&p).code(0);
    let ship = || {
        p.dt(&args(
            "transition-state",
            &[
                "--to", "ship", "--gate", "g2", "--next", "n", "--reason", "r",
            ],
        ))
    };
    ship().code(2).has("PROJ-1-report.md");
    reviewed(&p);
    std::fs::remove_file(p.path(".delivery/proj-1/logs/review-spec.md")).unwrap();
    ship().code(1).has("review-spec.md is missing");
    assert!(p.json(STATE)["gates"]["g2"].is_null());
    reviewed(&p);
    ship().code(0);
}
