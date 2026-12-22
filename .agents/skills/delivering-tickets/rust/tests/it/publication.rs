use crate::common::*;
use serde_json::{json, Value};

const BRANCH: &str = "feat/PROJ-1-demo";
fn published() -> (Project, Value) {
    let p = Project::new(json!({}), &[]);
    let base = p.git(&["rev-parse", "HEAD"]);
    p.git(&["update-ref", "refs/remotes/origin/main", &base]);
    p.git(&["switch", "-c", BRANCH]);
    p.write(STATE,state(json!({"phase":"publish","gates":{"g1":"2026-01-01","g2":"2026-01-02"},"slices":[{"id":"A","status":"done"},{"id":"B","status":"done","dependsOn":["A"]}]})));
    let head = p.commit("PROJ-1: implement");
    p.git(&[
        "update-ref",
        &format!("refs/remotes/origin/{BRANCH}"),
        &head,
    ]);
    let v = json!({"branch":BRANCH,"target":"main","pr":31,"head":head,"base":base,"status":"ready-to-merge","expected":["build","unit"],"checks":{"build":"pass","unit":"pass"},"mergeable":true,"policies":true});
    (p, v)
}
fn observe(p: &Project, v: &Value, args: &[&str]) -> Run {
    p.write(".git/provider.json", pretty(v));
    p.dt(&[
        &[
            "publication",
            "--key",
            "PROJ-1",
            "--snapshot",
            ".git/provider.json",
        ][..],
        args,
    ]
    .concat())
}

#[test]
fn ci_requires_current_head_base_and_all_applicable_checks() {
    let (p, v) = published();
    for bad in [
        json!({"head":"0".repeat(40)}),
        json!({"branch":"main"}),
        json!({"base":v["head"]}),
        json!({"checks":{"build":"pass"}}),
        json!({"checks":{"build":"pass","unit":"pass","extra":"pending"}}),
        json!({"expected":[]}),
        json!({"policies":false}),
        json!({"mergeable":false}),
        json!({"pr":0}),
    ] {
        let mut stale = v.clone();
        merge(&mut stale, bad);
        observe(&p, &stale, &[]).code(2);
    }
    p.dt(&["publication", "--key", "PROJ-1"])
        .code(0)
        .has("unknown");
    observe(&p, &v, &[]).code(0).has("ready-to-merge");
    p.git(&["update-ref", "-d", &format!("refs/remotes/origin/{BRANCH}")]);
    observe(&p, &v, &[]).code(2);
    let mut merged = v;
    merge(&mut merged, json!({"status":"merged","merged":true}));
    observe(&p, &merged, &[]).code(0).has("merged");
}

#[test]
fn resume_is_read_only_and_preserves_a_decline_only_for_its_pr() {
    let (p, mut v) = published();
    for status in [
        "pushed",
        "pr-open",
        "ci-running",
        "ci-failed",
        "ready-to-merge",
    ] {
        v["status"] = json!(status);
        v["pr"] = json!(if status == "pushed" { 0 } else { 31 });
        observe(&p, &v, &[]).code(0).has(status);
    }
    observe(&p, &v, &["--decision", "hold"]).code(0);
    p.dt_env(
        &["start-run", "--key", "PROJ-1", "--agent", "codex"],
        &[("DT_SESSION_ID", "resume")],
    )
    .code(0)
    .has("reference/pr-ci.md")
    .has(r#""hold":true"#);
    assert_eq!(p.git(&["status", "--porcelain"]), "");
    observe(&p, &v, &[]).code(0).has(r#""hold":true"#);
    observe(&p, &v, &["--decision", "resume"])
        .code(0)
        .has(r#""hold":false"#);
    observe(&p, &v, &["--decision", "hold"]).code(0);
    v["pr"] = json!(32);
    observe(&p, &v, &[]).code(0).has(r#""hold":false"#);
}

#[test]
fn repair_is_atomic_checks_dependencies_and_invalidates_review() {
    let (p, _) = published();
    let go = |args: &[&str]| {
        p.dt(&[
            &[
                "transition-state",
                "--key",
                "PROJ-1",
                "--to",
                "code",
                "--next",
                "fix",
                "--reason",
                "CI failure",
            ][..],
            args,
        ]
        .concat())
    };
    let before = p.read(STATE);
    go(&[]).code(1);
    go(&["--repair", "unknown"]).code(2);
    go(&["--repair", "B", "--repair", "A"])
        .code(1)
        .has("waits for A");
    assert_eq!(p.read(STATE), before);
    go(&["--repair", "A", "--repair", "B"]).code(0);
    let s = p.json(STATE);
    assert_eq!(s["currentSlice"], "A");
    assert_eq!(s["slices"][1]["status"], "todo");
    assert!(s["gates"]["g2"].is_null());
    assert_eq!(s["gates"]["g1"], "2026-01-01");
    assert!(s["respecFrom"].is_null());
}
#[test]
fn a_follow_up_must_have_its_own_commit() {
    let p = Project::new(json!({}), &[]);
    let old = p.git(&["rev-parse", "HEAD"]);
    p.git(&["switch", "-c", BRANCH]);
    p.write(STATE, state(json!({"phase":"g2","commits":[{"sha":old}]})));
    let go = |to: &str, extra: &[&str]| {
        p.dt(&[
            &[
                "transition-state",
                "--key",
                "PROJ-1",
                "--to",
                to,
                "--next",
                "n",
                "--reason",
                "r",
            ][..],
            extra,
        ]
        .concat())
    };
    go("ship", &["--gate", "g2"]).code(0);
    assert_eq!(p.json(STATE)["shipStart"], 1);
    go("publish", &[]).code(1).has("requires a ticket commit");
    p.dt(&[
        "set-state",
        "--key",
        "PROJ-1",
        "--push",
        &format!("commits={}", json!({"sha":old})),
    ])
    .code(0);
    go("publish", &[]).code(2).has("new ticket commit");
    p.dt(&[
        "set-state",
        "--key",
        "PROJ-1",
        "--set",
        &format!("commits={}", json!([{"sha":old}])),
    ])
    .code(0);
    let head = p.commit("PROJ-1: repair");
    p.dt(&[
        "set-state",
        "--key",
        "PROJ-1",
        "--push",
        &format!("commits={}", json!({"sha":head})),
    ])
    .code(0);
    go("done", &[]).code(1).has("use publish");
    go("publish", &[]).code(0).has("phases/7-publish.md");
}

#[test]
fn limited_targets_survive_resume_and_restrict_snapshots() {
    let (p, v) = published();
    for target in ["commit", "push"] {
        p.dt(&[
            "set-state",
            "--key",
            "PROJ-1",
            "--set",
            &format!("deliveryTarget={target}"),
        ])
        .code(0);
        p.dt(&["start-run", "--key", "PROJ-1", "--agent", "codex"])
            .code(0)
            .has(&format!("DELIVERY TARGET {target}"));
        observe(&p, &v, &[]).code(2).has("deliveryTarget");
        let check = p.dt(&["check-ship", "--key", "PROJ-1", "--before-push"]);
        if target == "commit" {
            check.code(2).has("excludes push");
        } else {
            check.code(0).has("SHIP OK");
        }
        let mut pushed = v.clone();
        pushed["status"] = json!("pushed");
        pushed["pr"] = Value::Null;
        observe(&p, &pushed, &[]).code(if target == "push" { 0 } else { 2 });
    }
}

#[test]
fn observation_evidence_is_consistent_and_sanitized() {
    let (p, mut v) = published();
    v["observedAt"] = json!("yesterday");
    observe(&p, &v, &[]).code(2);
    v["observedAt"] = json!("2026-12-01T00:00:00Z");
    v["runs"] = json!([{"id":"101","name":"unit","status":"pass","log":"private"}]);
    observe(&p, &v, &[]).code(2).has("missing run");
    v["runs"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"102","name":"build","status":"fail"}));
    observe(&p, &v, &[]).code(2).has("matching check");
    v["runs"][1]["status"] = json!("pass");
    observe(&p, &v, &[]).code(0).has("101").has("102");
    let cached = p.dt(&["publication", "--key", "PROJ-1"]);
    cached.code(0).has("observedAt");
    assert!(!cached.stdout.contains("private"));
}
