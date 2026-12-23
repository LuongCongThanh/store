//! State, transitions, start-run and source fingerprints.
use crate::common::*;
use serde_json::{json, Value};

fn args<'a>(command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    [&[command], &KEY[..], rest].concat()
}
fn ticket(over: Value) -> Project {
    Project::new(json!({}), &[(STATE, &state(over))])
}
fn real_api() -> Value {
    json!({"capabilities": {"real-api": {"enabled": true}}})
}
fn blocker(over: Value) -> Value {
    let mut b = json!({"ac":"AC1","summary":"s","since":"2026-01-01","request":"r","recheck":"c","decision":"wait","resumePhase":"code"});
    merge(&mut b, over);
    b
}

#[test]
fn check_state() {
    let slice =
        |id: &str, status: &str, deps: Value| json!({"id":id,"status":status,"dependsOn":deps});
    let cases: Vec<(&str, Value, &[&str], Value)> = vec![
        ("healthy", json!({}), &[], json!({})),
        (
            "minimal spec",
            json!({"phase":"spec","mode":null,"branch":null,"next":null}),
            &[],
            json!({}),
        ),
        (
            "expected phase",
            json!({}),
            &["--expect-phase", "plan"],
            json!({}),
        ),
        (
            "wrong phase",
            json!({}),
            &["--expect-phase", "verify"],
            json!({}),
        ),
        (
            "invalid metadata",
            json!({"key":"","type":"other","mode":"tiny","phase":"unknown","branch":"","next":"","pushMode":"x","gates":{"g1":"bad"}}),
            &[],
            json!({}),
        ),
        (
            "real API disabled",
            json!({"phase":"test-real"}),
            &[],
            json!({}),
        ),
        (
            "real API enabled",
            json!({"phase":"test-real"}),
            &[],
            real_api(),
        ),
        (
            "invalid blockers",
            json!({"phase":"blocked","blocked":[{"decision":"bad","resumePhase":"done"}]}),
            &[],
            json!({}),
        ),
        (
            "incomplete blocker",
            json!({"blocked":[{"ac":"AC1","decision":"maybe","resumePhase":"ship"}]}),
            &[],
            json!({}),
        ),
        (
            "valid blocker",
            json!({"phase":"blocked","blocked":[blocker(json!({"resumePhase":"spec"}))]}),
            &[],
            json!({}),
        ),
        ("empty blockers", json!({"phase":"blocked"}), &[], json!({})),
        (
            "commits and gates",
            json!({"commits":[{"sha":"ABC"},{"sha":"abcdef0"}],"gates":{"g2":"2026-12-16"}}),
            &[],
            json!({}),
        ),
        (
            "malformed commit",
            json!({"commits":["abc1234"]}),
            &[],
            json!({}),
        ),
        (
            "invalid graph",
            json!({"slices":[slice("S1","oops",json!(["missing"])),slice("S1","done",json!([]))]}),
            &[],
            json!({}),
        ),
        (
            "cycle and waiting",
            json!({"phase":"code","currentSlice":"B","slices":[slice("A","todo",json!(["B"])),slice("B","code",json!(["A"]))]}),
            &[],
            json!({}),
        ),
        (
            "missing current slice",
            json!({"phase":"code","slices":[slice("A","todo",json!([]))]}),
            &[],
            json!({}),
        ),
        (
            "unknown current slice",
            json!({"phase":"code","currentSlice":"S9","slices":[slice("A","todo",json!([]))]}),
            &[],
            json!({}),
        ),
        (
            "ready slice",
            json!({"phase":"code","currentSlice":"B","slices":[slice("A","done",json!([])),slice("B","code",json!(["A"]))]}),
            &[],
            json!({}),
        ),
        (
            "secret field",
            json!({"notes":{"api_key":"example-only"}}),
            &[],
            json!({}),
        ),
        (
            "secret token",
            json!({"notes":{"a":format!("token {JWT}")}}),
            &[],
            json!({}),
        ),
    ];
    for (name, over, extra, config) in cases {
        let p = Project::new(config, &[(STATE, &state(over))]);
        golden(
            &format!("check-state/{name}"),
            &p,
            &args("check-state", extra),
        );
    }
}

#[test]
fn check_state_reads_crlf_and_a_custom_accented_root() {
    let text = state(json!({"next":"Đọc tài liệu"})).replace('\n', "\r\n");
    let p = Project::new(
        json!({"paths":{"state":"hồ sơ"}}),
        &[("hồ sơ/proj-1/state.json", &text)],
    );
    p.dt(&args("check-state", &[]))
        .code(0)
        .line("STATE OK (plan)");
}

#[test]
fn check_state_without_a_state() {
    let p = Project::new(Value::Null, &[("README.md", "demo")]);
    golden("check-state/missing state", &p, &args("check-state", &[]));
    golden("check-state/missing key", &p, &["check-state"]);
}

#[test]
fn unreadable_input_is_an_error_and_changes_nothing() {
    let good = state(json!({}));
    let cases: [(&str, &str, &str); 5] = [
        ("{}", "{\"key\":", "Invalid JSON in "),
        ("{", &good, "Invalid JSON in delivery.config.json"),
        (
            "{}",
            &state(json!({"slices":{}})),
            "slices must be an array",
        ),
        (
            "{}",
            &state(json!({"schemaVersion":2})),
            "Unsupported schemaVersion in state.json: 2",
        ),
        (
            r#"{"schemaVersion":2}"#,
            &good,
            "Unsupported schemaVersion in delivery.config.json: 2",
        ),
    ];
    for (config, text, message) in cases {
        let p = Project::bare(&[("delivery.config.json", config), (STATE, text)]);
        for command in [
            args("check-state", &[]),
            args("set-state", &["--set", "next=x"]),
        ] {
            let r = p.dt(&command);
            r.code(2).has(message);
            assert_eq!(r.stdout, "");
        }
        assert_eq!(p.read(STATE), *text);
        assert_eq!(p.snapshot().len(), 2);
    }
}

#[test]
fn set_state() {
    let slices =
        json!({"slices":[{"id":"S1","status":"todo"}],"blocked":[blocker(json!({"ac":"AC2"}))]});
    let cases: Vec<(&str, Value, &[&str])> = vec![
        (
            "nested",
            slices.clone(),
            &[
                "--set",
                "slices.S1.status=done",
                "--push",
                "notes.history=[\"ok\"]",
            ],
        ),
        (
            "by index",
            slices.clone(),
            &[
                "--set",
                "slices.0.handoff={\"exports\":[]}",
                "--set",
                "blocked.AC2.recheck=y",
            ],
        ),
        (
            "values",
            json!({}),
            &[
                "--set",
                "notes.n=3",
                "--set",
                "notes.text=plain text",
                "--push",
                "devRecords={\"id\":\"R1\"}",
            ],
        ),
        (
            "restore gate",
            json!({}),
            &["--restore-gate", "g1=2026-01-02", "--evidence", "spec Q4"],
        ),
        (
            "restore without evidence",
            json!({}),
            &["--restore-gate", "g1=2026-01-02"],
        ),
        (
            "restore unknown gate",
            json!({}),
            &["--restore-gate", "g3=2026-02-03", "--evidence", "x"],
        ),
        (
            "restore bad date",
            json!({}),
            &["--restore-gate", "g1=today", "--evidence", "x"],
        ),
        ("phase is owned", json!({}), &["--set", "phase=done"]),
        ("invalid change", json!({}), &["--set", "mode=x"]),
        (
            "unknown item",
            json!({}),
            &["--set", "blocked.AC3.summary=changed"],
        ),
        ("push to text", json!({}), &["--push", "next=x"]),
        ("set below text", json!({}), &["--set", "next.deep=x"]),
        ("no field name", json!({}), &["--set", "=1"]),
        (
            "repair",
            json!({"commits":["abc1234"]}),
            &["--set", "commits=[]"],
        ),
        ("nothing to set", json!({}), &[]),
    ];
    for (name, over, extra) in cases {
        golden(
            &format!("set-state/{name}"),
            &ticket(over),
            &args("set-state", extra),
        );
    }
}

#[test]
fn transitions() {
    let next = ["--next", "Tiếp tục", "--reason", "approved"];
    let wait = blocker(json!({}));
    let done = json!([{"sha":"abcd123"}]);
    let cases: Vec<(&str, Value, &[&str], Value)> = vec![
        ("allowed", json!({}), &["--to", "g1"], json!({})),
        ("skipped phase", json!({}), &["--to", "code"], json!({})),
        (
            "gate approved",
            json!({"phase":"g1"}),
            &["--to", "code", "--gate", "g1"],
            json!({}),
        ),
        (
            "gate missing",
            json!({"phase":"g1"}),
            &["--to", "code"],
            json!({}),
        ),
        (
            "ship gate missing",
            json!({"phase":"g2"}),
            &["--to", "ship"],
            json!({}),
        ),
        (
            "open slice",
            json!({"phase":"code","slices":[{"id":"S1","status":"code"}]}),
            &["--to", "verify"],
            json!({}),
        ),
        (
            "done slices",
            json!({"phase":"code","slices":[{"id":"S1","status":"done"}]}),
            &["--to", "verify"],
            json!({}),
        ),
        (
            "real API off",
            json!({"phase":"code"}),
            &["--to", "test-real"],
            json!({}),
        ),
        (
            "real API skipped",
            json!({"phase":"code"}),
            &["--to", "verify"],
            real_api(),
        ),
        (
            "real API on",
            json!({"phase":"code"}),
            &["--to", "test-real"],
            real_api(),
        ),
        (
            "done without commit",
            json!({"phase":"ship"}),
            &["--to", "done"],
            json!({}),
        ),
        (
            "done clears the delta",
            json!({"phase":"ship","commits":done,"delta":{"acs":["A"]},"respecFrom":"code"}),
            &["--to", "done"],
            json!({}),
        ),
        (
            "bug without code",
            json!({"phase":"g1","type":"bug"}),
            &["--to", "g2", "--gate", "g1"],
            json!({}),
        ),
        (
            "story without code",
            json!({"phase":"g1"}),
            &["--to", "g2"],
            json!({}),
        ),
        (
            "respec to ship",
            json!({"phase":"respec","respecFrom":"ship","gates":{"g2":"2026-01-01"}}),
            &["--to", "ship"],
            json!({}),
        ),
        (
            "respec to ship refused",
            json!({"phase":"respec","respecFrom":"code","commits":[{"sha":"abc1234"}],"delta":{"acs":["AC1"]}}),
            &["--to", "ship"],
            json!({}),
        ),
        (
            "respec to done refused",
            json!({"phase":"respec","respecFrom":"code","delta":{"acs":["AC1"]}}),
            &["--to", "done"],
            json!({}),
        ),
        (
            "unblock",
            json!({"phase":"blocked","blocked":[wait]}),
            &["--to", "code", "--resolve-blocker", "AC1"],
            json!({}),
        ),
        (
            "still blocked",
            json!({"phase":"blocked","blocked":[wait]}),
            &["--to", "code"],
            json!({}),
        ),
        (
            "one of two resolved",
            json!({"phase":"blocked","blocked":[wait,blocker(json!({"ac":"AC2"}))]}),
            &["--to", "blocked", "--resolve-blocker", "AC1"],
            json!({}),
        ),
        (
            "other blocker remains",
            json!({"phase":"blocked","blocked":[wait,blocker(json!({"ac":"AC2"}))]}),
            &["--to", "code", "--resolve-blocker", "AC1"],
            json!({}),
        ),
        (
            "wrong resume phase",
            json!({"phase":"blocked","blocked":[wait]}),
            &["--to", "review", "--resolve-blocker", "AC1"],
            json!({}),
        ),
        (
            "resolve outside blocked",
            json!({"phase":"code"}),
            &["--to", "blocked", "--resolve-blocker", "AC9"],
            json!({}),
        ),
        (
            "continue keeps the blocker",
            json!({"phase":"blocked","blocked":[blocker(json!({"decision":"continue"}))]}),
            &["--to", "code"],
            json!({}),
        ),
        (
            "blocked to respec",
            json!({"phase":"blocked","blocked":[wait]}),
            &["--to", "respec"],
            json!({}),
        ),
        (
            "work in progress commit",
            json!({"phase":"blocked","blocked":[wait],"commits":[{"sha":"abc1234","note":"WIP"}]}),
            &["--to", "review"],
            json!({}),
        ),
    ];
    for (name, over, extra, config) in cases {
        let p = Project::new(config, &[(STATE, &state(over))]);
        golden_env(
            &format!("transition-state/{name}"),
            &p,
            &args("transition-state", &[extra, &next].concat()),
            &[("DT_SESSION_ID", "s-1"), ("DT_AGENT", "codex")],
            "",
        );
    }
    golden(
        "transition-state/usage",
        &ticket(json!({})),
        &args("transition-state", &[]),
    );
}

const PHASES: [&str; 13] = [
    "spec",
    "plan",
    "g1",
    "code",
    "test-real",
    "verify",
    "review",
    "g2",
    "ship",
    "publish",
    "done",
    "respec",
    "blocked",
];

/// Every pair of phases from a bare state: the whole transition table, refusals included.
#[test]
fn all_phase_pairs() {
    let p = Project::bare(&[]);
    let mut table = String::new();
    for from in PHASES {
        for to in PHASES {
            let before = state(json!({"phase":from}));
            p.write(STATE, &before);
            let r = p.dt(&args(
                "transition-state",
                &["--to", to, "--next", "n", "--reason", "r"],
            ));
            let refused: Vec<_> = r
                .stdout
                .lines()
                .filter_map(|l| l.strip_prefix("FAIL transition: "))
                .collect();
            if r.code == 0 {
                assert_eq!(p.json(STATE)["phase"], to);
            } else {
                assert_eq!(
                    p.read(STATE),
                    before,
                    "{from} -> {to} wrote a refused change"
                );
            }
            table += &format!(
                "{from} -> {to}: {}\n",
                if r.code == 0 {
                    "ok".into()
                } else {
                    refused.join("; ")
                }
            );
        }
    }
    let file = skill().join("rust/tests/golden/transition-state/all pairs.txt");
    if std::env::var_os("DT_BLESS").is_some() {
        std::fs::write(&file, &table).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(file).unwrap().replace('\r', ""),
        table
    );
}

#[test]
fn a_run_keeps_unknown_fields_gates_history_and_one_session() {
    let p = ticket(json!({"extension":{"value":"Đã ghi"}}));
    let env = [("DT_SESSION_ID", "s"), ("DT_AGENT", "codex")];
    let step = |rest: &[&str]| p.dt_env(&args(rest[0], &rest[1..]), &env).code(0).code;
    step(&[
        "transition-state",
        "--to",
        "g1",
        "--next",
        "n",
        "--reason",
        "r",
    ]);
    step(&[
        "transition-state",
        "--to",
        "code",
        "--gate",
        "g1",
        "--next",
        "n",
        "--reason",
        "r",
    ]);
    step(&["set-state", "--set", "next=done"]);
    let s = p.json(STATE);
    assert_eq!(s["extension"]["value"], "Đã ghi");
    assert_eq!(s["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(s["transitions"][1]["to"], "code");
    assert!(s["gates"]["g1"].is_string());
    assert!(s.get("schemaVersion").is_none());
}

#[test]
fn a_held_lock_is_a_conflict_and_is_left_alone() {
    let p = ticket(json!({}));
    p.write(&format!("{STATE}.lock"), "123");
    let before = p.read(STATE);
    p.dt(&args("set-state", &["--set", "next=other"]))
        .code(2)
        .has("State conflict");
    assert_eq!(p.read(STATE), before);
    assert_eq!(p.read(&format!("{STATE}.lock")), "123");
}

#[test]
fn concurrent_writers_never_lose_an_update() {
    let p = ticket(json!({"notes":{}}));
    let written: Vec<String> = std::thread::scope(|scope| {
        let p = &p;
        let workers: Vec<_> = (0..8)
            .map(|i| {
                scope.spawn(move || {
                    let set = format!("notes.w{i}=1");
                    let r = p.dt(&args("set-state", &["--set", &set]));
                    if r.code != 0 {
                        r.code(2).has("State conflict");
                    }
                    (r.code == 0).then(|| format!("w{i}"))
                })
            })
            .collect();
        workers
            .into_iter()
            .filter_map(|w| w.join().unwrap())
            .collect()
    });
    assert!(!written.is_empty());
    let notes = p.json(STATE)["notes"].as_object().unwrap().clone();
    assert_eq!(notes.len(), written.len(), "{written:?} {notes:?}");
    assert!(!p.exists(&format!("{STATE}.lock")));
}

// --- start-run

fn companion_names() -> Vec<String> {
    let doc = std::fs::read_to_string(skill().join("reference/companion-skills.md")).unwrap();
    doc.lines()
        .skip_while(|l| !l.starts_with("| Skill"))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .map(|l| l.split('`').nth(1).unwrap().to_string())
        .collect()
}
fn install_companions(p: &Project, dir: &str, skip: &str) {
    for name in companion_names().iter().filter(|n| *n != skip) {
        p.write(
            &format!("home/{dir}/{name}/SKILL.md"),
            format!("---\nname: {name}\ndescription: x\n---\nbody\n"),
        );
    }
}
const CODEX: [(&str, &str); 2] = [("DT_AGENT", "codex"), ("DT_SESSION_ID", "s-1")];

/// Issue #17: `start-run --key 83` started phase 1 although the ticket's state is under `83-suits`.
#[test]
fn start_run_resolves_a_bare_ticket_number() {
    let cfg = json!({"git":{"keyPattern":"\\d+"},"paths":{"tickets":"docs/tickets"}});
    let suits = state(json!({"key":"83-suits","branch":"main"}));
    let p = Project::new(
        cfg.clone(),
        &[
            (".delivery/83-suits/state.json", &suits),
            ("docs/tickets/todo/830-shirts.md", "# 830"),
            ("docs/tickets/84-hats/84-hats-spec.md", "# 84"),
        ],
    );
    let start = |key: &str| p.dt_env(&["start-run", "--key", key], &CODEX);
    start("83")
        .code(0)
        .line("KEY 83-suits (from 83): pass --key 83-suits to every later command")
        .lacks("NO STATE");
    // A ticket file names a ticket that has no state yet.
    start("830")
        .line("KEY 830-shirts (from 830): pass --key 830-shirts to every later command")
        .has("NO STATE for 830-shirts");
    // A ticket with a folder of its own: the files in it are that ticket's.
    start("84").line("KEY 84-hats (from 84): pass --key 84-hats to every later command");
    // The full key and an id with no ticket are left as they are.
    start("83-suits").lacks("KEY ");
    start("7").lacks("KEY ").has("NO STATE for 7");

    p.write("docs/tickets/done/83-socks.md", "# 83");
    start("83")
        .code(1)
        .has("KEY 83 names several tickets: 83-socks, 83-suits: pass the full key with --key")
        .lacks("NO STATE");
}

#[test]
fn start_run() {
    let cases: Vec<(&str, Value, Value)> = vec![
        (
            "sources and session",
            json!({"schemaVersion":1,"branch":"main","sources":{"ticket":{"version":3},"spec":{"sha256":"12345678901234567890"},"doc":{"updated":"2026-01-02"},"note":"manual"}}),
            json!({"schemaVersion":1}),
        ),
        (
            "open slices",
            json!({"branch":"main","phase":"code","currentSlice":"S1","slices":[{"id":"S1","status":"code","startedAt":"2026-01-01T00:00:00Z"},{"id":"S2","status":"code"},{"id":"S3","status":"done"}]}),
            json!({}),
        ),
        (
            "unknown config field",
            json!({"branch":"main"}),
            json!({"oops":1}),
        ),
        (
            "bad config values",
            json!({"branch":"main"}),
            json!({"git":{"flow":"merge"},"retro":{"every":0},"agents":["claude","cursor"],"capabilities":{"i18n":{"tool":"x"},"e2e":{"enabled":"yes"}},"projectScripts":[{"name":"seed"}],"docs":{"testing":["docs/testing/"],"standards":3}}),
        ),
        ("branch and mode", json!({"mode":"weird"}), json!({})),
        (
            "stale commit",
            json!({"branch":"main","commits":[{"sha":"deadbeef"}]}),
            json!({}),
        ),
        (
            "blocked",
            json!({"branch":"main","phase":"blocked","blocked":[blocker(json!({}))]}),
            json!({}),
        ),
        ("done", json!({"branch":"main","phase":"done"}), json!({})),
    ];
    for (name, over, config) in cases {
        let p = Project::new(config, &[(STATE, &state(over))]);
        golden_env(
            &format!("start-run/{name}"),
            &p,
            &args("start-run", &[]),
            &CODEX,
            "",
        );
    }
    let p = Project::new(Value::Null, &[("README.md", "demo")]);
    golden_env(
        "start-run/onboarding",
        &p,
        &args("start-run", &[]),
        &CODEX,
        "",
    );
    let p = Project::new(json!({}), &[]);
    golden_env("start-run/no agent", &p, &args("start-run", &[]), &[], "");
    golden_env(
        "start-run/bad agent",
        &p,
        &args("start-run", &["--agent", "vim"]),
        &[],
        "",
    );
    golden_env("start-run/no key", &p, &["start-run"], &[], "");
    install_companions(&p, ".agents/skills", "");
    golden_env("start-run/companions", &p, &["companion"], &CODEX, "");
    golden_env(
        "start-run/no folder for this agent",
        &p,
        &["companion", "--agent", "claude"],
        &[],
        "",
    );
    let p = Project::new(json!({}), &[]);
    install_companions(&p, ".claude/plugins/cache/mattpocock/skills", "tdd");
    golden_env(
        "start-run/companion missing",
        &p,
        &["companion", "--agent", "claude"],
        &[],
        "",
    );
}

#[test]
fn inventory_names_companions_by_frontmatter_plugin_prefix_or_folder() {
    let p = Project::new(
        json!({"companions":{"roots":{"codex":["~/custom","tools/skills"]}}}),
        &[],
    );
    let names = companion_names();
    for (i, name) in names.iter().enumerate() {
        match i % 4 {
            0 => p.write(
                &format!("home/custom/x{i}/SKILL.md"),
                format!("---\nname: \"mattpocock-skills:{name}\"\n---\n"),
            ),
            1 => p.write(&format!("tools/skills/{name}/SKILL.md"), "no frontmatter"),
            2 => p.write(
                &format!("home/.codex/skills/x{i}/SKILL.md"),
                format!("---\r\nname: {name}\r\n---\r\n"),
            ),
            _ => p.write(
                &format!("home/.codex/plugins/a/b/{name}/SKILL.md"),
                format!("---\nname: {name}\n---\n"),
            ),
        }
    }
    p.dt_env(&["companion"], &CODEX)
        .line(&format!("COMPANIONS OK ({})", names.len()));
    let hidden = Project::new(json!({}), &[]);
    for name in &names {
        hidden.write(
            &format!("home/.codex/skills/node_modules/{name}/SKILL.md"),
            format!("---\nname: {name}\n---\n"),
        );
    }
    hidden
        .dt_env(&["companion"], &CODEX)
        .code(1)
        .line("COMPANION MISSING tdd");
}

#[test]
fn start_run_detects_the_agent_and_records_each_session_once() {
    let p = ticket(json!({"branch":"main"}));
    for (variable, agent) in [
        ("CODEX_SESSION_ID", "codex"),
        ("CLAUDE_CODE_SESSION_ID", "claude"),
        ("COPILOT_SESSION_ID", "copilot"),
    ] {
        for _ in 0..2 {
            p.dt_env(&args("start-run", &[]), &[(variable, agent)])
                .line(&format!("AGENT {agent}"));
        }
        let sessions = p.json(STATE)["sessions"].as_array().unwrap().clone();
        assert_eq!(sessions.last().unwrap()["agent"], agent);
        assert_eq!(sessions.iter().filter(|s| s["id"] == agent).count(), 1);
    }
    for (env, agent) in [
        (("CLAUDECODE", "1"), "claude"),
        (("CODEX_HOME", "/x"), "codex"),
        (("COPILOT_AGENT", "1"), "copilot"),
        (("GITHUB_COPILOT_X", "1"), "copilot"),
    ] {
        p.dt_env(&args("start-run", &[]), &[env])
            .line(&format!("AGENT {agent}"));
    }
    p.dt_env(
        &args("start-run", &[]),
        &[("DT_AGENT", "codex"), ("CLAUDECODE", "1")],
    )
    .line("AGENT codex");
    p.dt_env(&args("start-run", &[]), &[("DT_AGENT", "other")])
        .has("AGENT unknown");
}

#[test]
fn start_run_warns_about_uncommitted_files_of_other_tickets() {
    let p = Project::new(json!({}), &[]);
    let warn = "WARN uncommitted files of other tickets: .delivery/proj-2/state.json, docs/tickets/PROJ-2/PROJ-2-spec.md: commit them on their ticket's branch first";
    p.write(".delivery/proj-2/state.json", "{}");
    p.write("docs/tickets/PROJ-2/PROJ-2-spec.md", "spec");
    p.write(".delivery/retro-queue.md", "notes");
    p.write("docs/tickets/PROJ-1/PROJ-1-spec.md", "this ticket");
    p.dt_env(&args("start-run", &[]), &CODEX)
        .line(warn)
        .lacks("retro-queue")
        .has("NO STATE for PROJ-1");
    p.write(STATE, state(json!({"branch":"main","phase":"plan"})));
    p.dt_env(&args("start-run", &[]), &CODEX)
        .line(warn)
        .lacks("proj-1/state.json");
    p.git(&["add", "-A"]);
    p.git(&["stash", "-q"]);
    p.dt_env(&args("start-run", &[]), &CODEX)
        .lacks("WARN uncommitted");
}

#[test]
fn start_run_names_the_project_gotchas_where_code_is_touched() {
    let p = Project::new(
        json!({"paths":{"gotchas":"docs/bẫy/"}}),
        &[
            ("docs/bẫy/b.md", "b"),
            ("docs/bẫy/a.md", "a"),
            ("docs/bẫy/notes.txt", "x"),
        ],
    );
    for phase in ["code", "verify", "review", "plan", "ship"] {
        p.write(STATE, state(json!({"branch":"main","phase":phase})));
        let r = p.dt_env(&args("start-run", &[]), &CODEX);
        if matches!(phase, "plan" | "ship") {
            r.lacks("docs/bẫy");
        } else {
            r.has("READ docs/bẫy/a.md\nREAD docs/bẫy/b.md\n")
                .lacks("notes.txt");
        }
    }
    std::fs::remove_dir_all(p.path("docs/bẫy")).unwrap();
    p.write(STATE, state(json!({"branch":"main","phase":"code"})));
    p.dt_env(&args("start-run", &[]), &CODEX).lacks("docs/bẫy");
}

#[test]
fn start_run_finds_rewritten_history_and_commits_ahead_of_the_state() {
    let p = Project::new(json!({}), &[("src/a.js", "a")]);
    p.git(&["switch", "-q", "-c", "feat/PROJ-1-demo"]);
    p.write("src/a.js", "b");
    let sha = p.commit("PROJ-1: add a");
    p.git(&["update-ref", "refs/remotes/origin/feat/PROJ-1-demo", &sha]);
    p.write(
        STATE,
        state(json!({"commits":[{"sha":"deadbeefdeadbeef","date":"2026-01-01"}]})),
    );
    golden_env("start-run/history", &p, &args("start-run", &[]), &CODEX, "");
}

const SNAPSHOT: &str = ".delivery/proj-1/sources/spec.md";

#[test]
fn source_fingerprints() {
    let sources = json!({"branch":"main","sources":{"ticket":{"snapshot":SNAPSHOT},"spec":null}});
    let p = ticket(sources.clone());
    golden(
        "check-source-fingerprint/missing snapshot",
        &p,
        &args("check-source-fingerprint", &["--update"]),
    );
    p.write(SNAPSHOT, "abc");
    golden(
        "check-source-fingerprint/no manifest",
        &p,
        &args("check-source-fingerprint", &["--check"]),
    );
    p.write(".delivery/proj-1/sources/mockups/màn hình/a.png", [0, 255]);
    golden(
        "check-source-fingerprint/update",
        &p,
        &args("check-source-fingerprint", &["--update"]),
    );
    golden(
        "check-source-fingerprint/ok",
        &p,
        &args("check-source-fingerprint", &["--check"]),
    );
    p.write(SNAPSHOT, "edited");
    p.write(".delivery/proj-1/sources/mockups/b.png", "new");
    std::fs::remove_file(p.path(".delivery/proj-1/sources/mockups/màn hình/a.png")).unwrap();
    golden(
        "check-source-fingerprint/changed",
        &p,
        &args("check-source-fingerprint", &["--check"]),
    );
    golden_env(
        "start-run/changed source",
        &p,
        &args("start-run", &[]),
        &CODEX,
        "",
    );
    golden(
        "check-source-fingerprint/usage",
        &p,
        &args("check-source-fingerprint", &[]),
    );
}

#[test]
fn an_old_g2_approval_never_covers_reworked_code() {
    let gates = json!({"g1":"2026-01-01","g2":"2026-01-02"});
    let go = |p: &Project, to: &str, extra: &[&str]| {
        let step = ["--to", to, "--next", "n", "--reason", "r"];
        p.dt(&args("transition-state", &[&step, extra].concat()))
    };
    let p = ticket(json!({"phase":"ship","respecFrom":"ship","gates":gates}));
    for to in ["respec", "code"] {
        go(&p, to, &[]).code(0);
    }
    assert_eq!(p.json(STATE)["gates"]["g2"], Value::Null);
    for to in ["verify", "review", "g2"] {
        go(&p, to, &[]).code(0);
    }
    go(&p, "ship", &[]).code(1).has("requires gates.g2");
    go(&p, "ship", &["--gate", "g2"]).code(0);

    // Asking again at G2 drops the earlier answer too; G1 stays.
    let p = ticket(json!({"phase":"review","gates":gates}));
    go(&p, "g2", &[]).code(0);
    assert_eq!(p.json(STATE)["gates"], json!({"g1":"2026-01-01","g2":null}));
}

#[test]
fn a_respec_without_changes_after_the_commit_goes_on_to_done() {
    let respec = |over: Value| {
        let mut s = json!({"phase":"respec","respecFrom":"ship","commits":[{"sha":"abcd123"}],"gates":{"g1":"2026-01-01","g2":"2026-01-02"}});
        merge(&mut s, over);
        let p = ticket(s);
        let code = p
            .dt(&args(
                "transition-state",
                &["--to", "done", "--next", "n", "--reason", "r"],
            ))
            .code;
        (code, p.json(STATE)["gates"]["g2"].clone())
    };
    assert_eq!(respec(json!({})), (0, json!("2026-01-02")));
    assert_eq!(respec(json!({"commits":[]})).0, 1);
    for field in ["acs", "files", "tests", "tcs"] {
        assert_eq!(respec(json!({"delta":{(field):["change"]}})).0, 1);
        assert_eq!(respec(json!({"delta":{(field):"malformed"}})).0, 1);
    }
    assert_eq!(
        respec(json!({"delta":{"base":"abc","acs":[],"files":[]}})).0,
        0
    );
    assert_eq!(respec(json!({"respecFrom":"code"})).0, 1);
}

#[test]
fn handoff_keeps_gate_and_slice_even_with_colliding_session_ids() {
    let p = ticket(
        json!({"branch":"main","phase":"g1","next":"answer Q2","notes":{"Q1":"approved"},
        "slices":[{"id":"S1","status":"todo","handoff":{"forNext":["use existing adapter"]}}]}),
    );
    let before = p.json(STATE);
    p.dt(&args("start-run", &[]))
        .code(1)
        .has("AGENT unknown")
        .lacks("PHASE");
    assert_eq!(before, p.json(STATE));
    for (i, agent) in ["claude", "codex", "copilot"].iter().enumerate() {
        let r = p.dt_env(
            &args("start-run", &["--agent", agent]),
            &[("DT_SESSION_ID", "same")],
        );
        r.code(0).has("next: answer Q2").has("reference/resume.md");
        if i > 0 {
            r.has("HANDOFF");
        }
        let mut s = p.json(STATE);
        assert_eq!(s["sessions"].as_array().unwrap().len(), i + 1);
        s.as_object_mut().unwrap().remove("sessions");
        assert_eq!(s, before);
    }
    for agent in ["claude", "copilot"] {
        p.dt_env(
            &args("start-run", &["--agent", agent]),
            &[("DT_SESSION_ID", "same")],
        )
        .code(0)
        .has("HANDOFF");
        let sessions = p.json(STATE)["sessions"].clone();
        assert_eq!(sessions.as_array().unwrap().len(), 3);
        assert_eq!(sessions[2]["agent"], agent);
    }
}

#[test]
fn changed_scope_at_g2_requires_verification_review_and_fresh_approval() {
    let p = ticket(json!({"phase":"g2","gates":{"g1":"2026-01-01","g2":"2026-01-02"}}));
    let go = |to: &str, extra: &[&str]| {
        p.dt(&args(
            "transition-state",
            &[&["--to", to, "--next", "n", "--reason", "r"][..], extra].concat(),
        ))
    };
    go("review", &[]).code(1);
    go("code", &["--gate", "g2"]).code(2).has("matching gate");
    go("code", &[]).code(0);
    assert!(p.json(STATE)["gates"]["g2"].is_null());
    go("review", &[]).code(1);
    go("verify", &[]).code(0);
    go("review", &[]).code(0);
    go("g2", &["--gate", "g2"]).code(2).has("matching gate");
    go("g2", &[]).code(0);
    go("ship", &[]).code(1);
    go("ship", &["--gate", "g2"]).code(0);
}

#[test]
fn resolve_uses_only_the_requested_locked_companion() {
    use sha2::{Digest, Sha256};
    let p = Project::new(json!({}), &[]);
    let body = "---\nname: tdd\n---\n";
    let hash = format!("{:x}", Sha256::digest(body));
    p.write(
        "skill/config/companions.lock.json",
        pretty(&json!({"skills":{"tdd":{"revision":"test","sha256":hash}}})),
    );
    let root = posix(&p.path("skill"));
    let run = || {
        p.dt_env(
            &["companion", "--name", "tdd", "--agent", "codex"],
            &[("DT_SKILL_ROOT", &root)],
        )
    };
    run().code(1).has("UNVERIFIED");
    p.write("home/.agents/skills/other/SKILL.md", "other");
    run().code(1).has("MISSING tdd");
    p.write("home/.agents/skills/tdd/SKILL.md", "old");
    run().code(1).has("DRIFT tdd");
    p.write(
        "home/.codex/plugins/group/correct/SKILL.md",
        body.replace('\n', "\r\n"),
    );
    run().code(0).has("correct").lacks("MISSING");
    p.write("home/.claude/skills/tdd/SKILL.md", "outdated");
    p.write("home/.agents/skills/tdd/SKILL.md", body);
    p.dt_env(
        &["companion", "--name", "tdd", "--agent", "claude"],
        &[("DT_SKILL_ROOT", &root)],
    )
    .code(0)
    .has(".agents/skills/tdd/SKILL.md");
    let lock: Value = serde_json::from_str(
        &std::fs::read_to_string(skill().join("config/companions.lock.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        lock["skills"].as_object().unwrap().len(),
        companion_names().len()
    );
    for name in companion_names() {
        assert_eq!(lock["skills"][name]["sha256"].as_str().unwrap().len(), 64);
    }
}

#[test]
fn delivery_metrics_count_rework_without_guessing_cost() {
    let p = ticket(
        json!({"transitions":[{"from":"review","to":"g2","at":"2026-01-01T00:00:00Z"},{"from":"g2","to":"code","at":"2026-01-01T00:01:00Z"}]}),
    );
    for cmd in [&["metrics", "--key", "PROJ-1"], &["metrics", "--last", "1"]] {
        let r = p.dt(cmd);
        r.code(0);
        let data: Value = serde_json::from_str(&r.stdout).unwrap();
        assert_eq!(data[0]["reopenedGates"], 1);
        assert_eq!(data[0]["phaseSeconds"]["g2"], 60);
        assert!(data[0]["tokens"].is_null());
    }
}

#[test]
fn no_slice_bug_uses_short_g2_and_review_stops_there() {
    let p = ticket(json!({"phase":"g1","type":"bug","slices":[],"deliveryTarget":"review"}));
    let go = |to: &str, gate: &str| {
        p.dt(&args(
            "transition-state",
            &["--to", to, "--gate", gate, "--next", "n", "--reason", "r"],
        ))
    };
    go("code", "g1").code(1).has("short G2");
    go("g2", "g1").code(0);
    go("ship", "g2").code(1).has("deliveryTarget review");
    assert_eq!(p.json(STATE)["phase"], "g2");
    assert!(p.json(STATE)["gates"]["g2"].is_null());
    p.dt(&args("set-state", &["--set", "deliveryTarget=merge"]))
        .code(1)
        .has("deliveryTarget");
    assert_eq!(p.json(STATE)["deliveryTarget"], "review");
    p.dt(&args("set-state", &["--set", "deliveryTarget=commit"]))
        .code(0);
    go("ship", "g2").code(0);
}
