//! Git and agent hooks, called the way git and Claude Code call them.
use crate::common::*;
use serde_json::{json, Value};
use std::process::Command;

const FOCUS: &str = "FOCUSED_TEST_MARKER";

fn hook(name: &str, p: &Project, case: &str, args: &[&str], input: &str) {
    golden_env(
        &format!("hook/{name}/{case}"),
        p,
        &[&["hook", name], args].concat(),
        &[],
        input,
    );
}

#[test]
fn commit_msg() {
    let ok = [
        ("plain", "PROJ-1: add discount rule\n"),
        ("comments", "# comment\nPROJ-1: add rule\r\n# more"),
        ("merge", "Merge branch dev into feat/x"),
        ("fixup", "fixup! add rule"),
    ];
    let red = [
        ("no key", "add discount rule"),
        ("attribution", "PROJ-1: add rule\n\nGenerated with a tool"),
        ("robot", "PROJ-1: add rule\n\n🤖"),
        (
            "co-author",
            "PROJ-1: add rule\n\nCo-Authored-By: GitHub Copilot <x@example.com>",
        ),
        ("both", "Claude did this"),
        ("empty", "\n# only a comment\n"),
    ];
    let p = Project::new(json!({}), &[]);
    for (name, message) in ok.iter().chain(&red) {
        p.write("msg", message);
        hook("commit-msg", &p, name, &["msg"], "");
    }
    for (name, _) in ok {
        let file = skill().join(format!("rust/tests/golden/hook/commit-msg/{name}.txt"));
        assert!(
            std::fs::read_to_string(file)
                .unwrap()
                .contains("\nexit 0\n"),
            "{name}"
        );
    }
}

#[test]
fn commit_msg_follows_the_project_format_from_a_subfolder() {
    let config = json!({"git":{"keyPattern":"SHOP-\\d+","commitFormat":"[<KEY>] <type>: <description>"},"guards":{"attributionPatterns":[]}});
    let p = Project::new(config, &[("src/deep/x", "x")]);
    let check = |message: &str| {
        p.write("msg", message);
        let mut c = Command::new(env!("CARGO_BIN_EXE_dt"));
        c.args(["hook", "commit-msg", "../../msg"]);
        p.command_in("src/deep", c, &[], "").code
    };
    assert_eq!(
        check("[SHOP-12] fix: round totals\n\nGenerated with a tool"),
        0
    );
    assert_eq!(check("[OTHER-12] fix: round totals"), 1);
    assert_eq!(check("SHOP-12: round totals"), 1);
}

#[test]
fn a_broken_config_blocks_every_git_hook() {
    let p = Project::bare(&[("delivery.config.json", "{"), ("msg", "PROJ-1: x")]);
    p.git(&["init", "-q"]);
    for args in [
        &["hook", "commit-msg", "msg"][..],
        &["hook", "pre-commit"],
        &["hook", "pre-push"],
    ] {
        let r = p.dt(args);
        assert_ne!(r.code, 0, "{args:?}");
        r.has("Invalid JSON in ");
    }
    p.write(
        "delivery.config.json",
        r#"{"git":{"branchPattern":"("},"guards":{"forbiddenTestPatterns":["("]}}"#,
    );
    p.write("a.test.js", "x");
    p.git(&["add", "-A"]);
    assert_ne!(p.dt(&["hook", "pre-commit"]).code, 0);
}

#[test]
fn pre_commit() {
    let p = Project::new(
        json!({"guards":{"forbiddenTestPatterns":[FOCUS],"generatedPaths":["dist/"]}}),
        &[],
    );
    hook("pre-commit", &p, "nothing staged", &[], "");
    for (f, text) in [
        (".env.local", "A=1"),
        ("config/.auth/state.json", "{}"),
        ("certs/key.pem", "x"),
        ("dist/app.js", "x"),
        ("src/a.test.js", FOCUS),
        ("src/b.test.js", "ok"),
        ("src/c.js", FOCUS),
        ("src/Đơn hàng.test.js", FOCUS),
        ("deep/dir/.env", "A=1"),
        ("src/env.js", "x"),
    ] {
        p.write(f, text);
    }
    p.git(&["add", "-A", "-f"]);
    p.write("src/b.test.js", FOCUS);
    hook("pre-commit", &p, "every guard", &[], "");
    p.git(&["reset", "-q"]);
    p.git(&["add", "src/env.js"]);
    hook("pre-commit", &p, "clean", &[], "");
}

#[test]
fn pre_push() {
    let p = Project::new(json!({}), &[("a", "a")]);
    let base = p.git(&["rev-parse", "HEAD"]);
    p.write("a", "b");
    let tip = p.commit("PROJ-1: b");
    p.git(&["switch", "-q", "-c", "side", &base]);
    p.write("a", "c");
    let side = p.commit("PROJ-1: c");
    let zero = "0".repeat(40);
    let cases = [
        ("fast forward", format!("refs/heads/x {tip} refs/heads/feat/PROJ-1-x {base}\n")),
        ("new branch", format!("refs/heads/x {tip} refs/heads/feat/PROJ-1-x {zero}\n")),
        ("protected", format!("refs/heads/main {tip} refs/heads/main {base}\n")),
        ("delete protected", format!("(delete) {zero} refs/heads/master {base}\n")),
        ("force", format!("refs/heads/x {side} refs/heads/feat/PROJ-1-x {tip}\n")),
        ("unknown remote commit", format!("refs/heads/x {tip} refs/heads/feat/PROJ-1-x {}\n", "d".repeat(40))),
        ("bad name", format!("refs/heads/x {tip} refs/heads/my_branch {zero}\n")),
        ("delete and tag", format!("(delete) {zero} refs/heads/old-name {base}\nrefs/tags/v1 {tip} refs/tags/v1 {zero}\n")),
        ("two problems", format!("refs/heads/main {tip} refs/heads/main {base}\r\nrefs/heads/x {tip} refs/heads/my_branch {zero}\r\n")),
        ("nothing", String::new()),
    ];
    for (name, input) in &cases {
        hook(
            "pre-push",
            &p,
            name,
            &["origin", "https://example.com/x.git"],
            input,
        );
    }
    for (name, _) in &cases[..2] {
        let file = skill().join(format!("rust/tests/golden/hook/pre-push/{name}.txt"));
        assert!(
            std::fs::read_to_string(file)
                .unwrap()
                .contains("\nexit 0\n"),
            "{name}"
        );
    }
}

/// The pre-commit framework passes the push through variables and leaves stdin empty.
#[test]
fn pre_push_reads_the_pre_commit_framework_variables() {
    let p = Project::new(json!({}), &[("a", "a")]);
    let base = p.git(&["rev-parse", "HEAD"]);
    p.write("a", "b");
    let tip = p.commit("PROJ-1: b");
    let push = |from: &str, branch: &str| {
        let branch = format!("refs/heads/{branch}");
        p.dt_env(
            &["hook", "pre-push"],
            &[
                ("PRE_COMMIT_FROM_REF", from),
                ("PRE_COMMIT_TO_REF", &tip),
                ("PRE_COMMIT_REMOTE_BRANCH", &branch),
            ],
        )
    };
    push(&base, "main")
        .code(1)
        .has("push to protected branch main");
    push(&base, "feat/PROJ-1-x").code(0);
    push(&"0".repeat(40), "my_branch")
        .code(1)
        .has("new branch \"my_branch\"");
}

// --- Claude Code hooks

fn session(p: &Project) -> String {
    let id = p
        .root
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    format!("it/{id}")
}
fn claude(p: &Project, name: &str, input: Value) -> Run {
    let root = p.root.display().to_string();
    let mut c = Command::new(env!("CARGO_BIN_EXE_dt"));
    c.args(["hook", name]);
    p.command(c, &[("CLAUDE_PROJECT_DIR", &root)], &input.to_string())
}
fn edit(p: &Project, file: &str) {
    let path = p.path(file).display().to_string();
    claude(
        p,
        "track-edits",
        json!({"session_id":session(p),"tool_input":{"file_path":path}}),
    )
    .code(0);
}

#[test]
fn verify_on_stop_keeps_the_agent_working_while_a_check_is_red() {
    let config =
        |lint: &str, test: &str| pretty(&json!({"commands":{"lintFiles":lint,"testFiles":test}}));
    let p = Project::new(
        Value::Null,
        &[
            ("src/a.js", "a"),
            ("src/a.test.js", "t"),
            ("src/b.ts", "b"),
            ("src/b.spec.ts", "t"),
            ("py/c.py", "c"),
            ("py/test_c.py", "t"),
            ("src/d.js", "d"),
            ("notes.md", "n"),
        ],
    );
    p.write(
        "delivery.config.json",
        config("echo lint {files}", "echo ran {files}&& exit 1"),
    );
    let stop = || claude(&p, "verify-on-stop", json!({"session_id":session(&p)}));
    stop().code(0);
    for f in [
        "src/a.js", "src/a.js", "src/b.ts", "py/c.py", "src/d.js", "notes.md",
    ] {
        edit(&p, f);
    }
    claude(
        &p,
        "verify-on-stop",
        json!({"session_id":session(&p),"stop_hook_active":true}),
    )
    .code(0);
    let red = stop();
    assert_eq!(red.code, 2, "{}", red.all());
    assert_eq!(red.stdout, "");
    let q = if cfg!(windows) { "\"" } else { "" };
    red.has("verify-on-stop: checks failed for 4 edited file(s).")
        .has("## tests (3 file(s))");
    red.has(&format!(
        "ran {q}py/test_c.py{q} {q}src/a.test.js{q} {q}src/b.spec.ts{q}"
    ));
    stop().code(2);
    p.write(
        "delivery.config.json",
        config("echo bad style&& exit 3", "echo ran"),
    );
    stop().code(2).has("## lint\nbad style").lacks("## tests");
    p.write("delivery.config.json", config("echo lint", "echo ran"));
    stop().code(0);
    p.write("delivery.config.json", config("exit 1", "exit 1"));
    stop().code(0);
}

#[test]
fn verify_on_stop_ignores_files_outside_the_project_and_caps_the_list() {
    let p = Project::new(json!({"commands":{"lintFiles":"exit 1"}}), &[]);
    let outside = p.root.parent().unwrap().join("other.js");
    std::fs::write(&outside, "x").unwrap();
    claude(
        &p,
        "track-edits",
        json!({"session_id":session(&p),"tool_input":{"file_path":outside.display().to_string()}}),
    )
    .code(0);
    claude(
        &p,
        "track-edits",
        json!({"session_id":session(&p),"tool_input":{}}),
    )
    .code(0);
    claude(&p, "verify-on-stop", json!({"session_id":session(&p)})).code(0);
    for i in 0..52 {
        p.write(&format!("src/f{i}.rs"), "x");
        edit(&p, &format!("src/f{i}.rs"));
    }
    claude(&p, "verify-on-stop", json!({"session_id":session(&p)}))
        .code(2)
        .has("50 edited file(s) (2 more not checked)");
    p.write("delivery.config.json", "{}");
    claude(&p, "verify-on-stop", json!({"session_id":session(&p)})).code(0);
}

/// Exit 2 would tell Claude Code to keep the agent working, so a hook that cannot run must not use it.
#[test]
fn a_failing_agent_hook_never_looks_like_a_red_check() {
    let p = Project::bare(&[("delivery.config.json", "{")]);
    p.write("a.js", "x");
    edit(&p, "a.js");
    claude(&p, "verify-on-stop", json!({"session_id":session(&p)}))
        .code(1)
        .has("Invalid JSON");
    claude(&p, "track-edits", json!("nonsense")).code(0);
    let mut c = Command::new(env!("CARGO_BIN_EXE_dt"));
    c.args(["hook", "track-edits"]);
    p.command(c, &[], "{").code(1);
    p.dt(&["hook", "nope"]).code(2).has("Usage: hook ");
    p.dt(&["hook"]).code(2);
}

#[test]
fn commit_msg_accepts_the_key_of_a_ticket_the_project_tracks() {
    let p = Project::new(json!({}), &[]);
    let check = |message: &str| {
        p.write("msg", message);
        p.dt(&["hook", "commit-msg", "msg"]).code
    };
    assert_eq!(check("login.v2: add form"), 1);
    p.write(".delivery/login.v2/state.json", r#"{"key":"login.v2"}"#);
    p.write(".delivery/broken/state.json", "{");
    p.write(".delivery/retro-queue.md", "");
    assert_eq!(check("login.v2: add form"), 0);
    assert_eq!(check("PROJ-1: add form"), 0);
    assert_eq!(check("loginxv2: add form"), 1);
    assert_eq!(check("logout: add form"), 1);
}
