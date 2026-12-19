//! Installing the hooks, and the installed launcher as git and Claude Code run it.
use crate::{common::*, server::Server};
use serde_json::{json, Value};
use std::{path::PathBuf, process::Command};

const HOOKS: &str = ".delivery/hooks";
const LOCK: &str = ".delivery/hooks/dt.lock";

/// The shell that Git ships, which is not on PATH in every Windows terminal.
pub fn sh() -> PathBuf {
    if !cfg!(windows) {
        return "sh".into();
    }
    let out = Command::new("git")
        .arg("--exec-path")
        .output()
        .unwrap()
        .stdout;
    let exec = PathBuf::from(String::from_utf8(out).unwrap().trim());
    exec.ancestors().nth(3).unwrap().join("bin/sh.exe")
}
/// Every command of a test shares one cache, outside the project, never the user's own.
struct Hooked(Project);
impl Hooked {
    fn cache(&self) -> String {
        self.0
            .root
            .parent()
            .unwrap()
            .join("cache dự án")
            .display()
            .to_string()
    }
    fn run(&self, program: PathBuf, args: &[&str], env: &[(&str, &str)], input: &str) -> Run {
        let cache = self.cache();
        let mut c = Command::new(program);
        c.args(args);
        self.0.command(
            c,
            &[&[("DT_CACHE_DIR", cache.as_str())], env].concat(),
            input,
        )
    }
    fn install(&self, args: &[&str]) -> Run {
        self.run(
            env!("CARGO_BIN_EXE_dt").into(),
            &[&["install-hooks"], args].concat(),
            &[],
            "",
        )
    }
    fn launcher(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        self.run(sh(), &[&[".delivery/hooks/dt.sh"], args].concat(), env, "")
    }
    fn commit(&self, message: &str) -> Run {
        self.run(
            "git".into(),
            &["commit", "--allow-empty", "-m", message],
            &[],
            "",
        )
    }
    fn cached(&self) -> PathBuf {
        let lock = self.0.read(LOCK);
        let sum = lock
            .lines()
            .find_map(|l| l.strip_prefix("sha256 "))
            .unwrap()
            .split_once(' ')
            .unwrap()
            .1;
        PathBuf::from(self.cache())
            .join(sum)
            .join(format!("dt{}", std::env::consts::EXE_SUFFIX))
    }
}
fn hooked(config: Value, files: &[(&str, &str)]) -> Hooked {
    Hooked(Project::new(config, files))
}
fn target(h: &Hooked) -> String {
    let lock = h.0.read(LOCK);
    lock.lines()
        .find_map(|l| l.strip_prefix("sha256 "))
        .unwrap()
        .split_once(' ')
        .unwrap()
        .0
        .into()
}

#[test]
fn plain_git_hooks_guard_commits_and_pushes_offline() {
    let h = hooked(json!({}), &[("a", "a")]);
    let before = h.0.snapshot();
    h.install(&[])
        .code(0)
        .line("PLAN only: nothing written. Rerun with --write after the user approves.")
        .has("COPY .delivery/hooks/dt.sh");
    assert_eq!(h.0.snapshot(), before);
    h.install(&["--write"]).code(0).line("HOOKS DONE (6 written)").has("CREATED .git/hooks/commit-msg (git): sh \".delivery/hooks/dt.sh\" hook commit-msg \"$1\"").has("NOTE .git/hooks is not committed");
    h.install(&["--write"])
        .line("HOOKS DONE (0 written)")
        .line("SAME .delivery/hooks/dt.lock")
        .line("WIRED .git/hooks/pre-push");
    assert!(h.0.read(LOCK).starts_with("version "));

    h.commit("no key").code(1).has("✖ commit-msg rejected:");
    h.commit("PROJ-1: fine").code(0);
    h.0.write("src/a.test.js", "it.only('x', () => {})");
    h.0.git(&["add", "src"]);
    h.commit("PROJ-1: focused")
        .code(1)
        .has("focused or skipped test in src/a.test.js");
    h.0.git(&["reset", "-q"]);

    let remote =
        h.0.root
            .parent()
            .unwrap()
            .join("remote.git")
            .display()
            .to_string();
    h.0.git(&["init", "-q", "--bare", &remote]);
    h.0.git(&["remote", "add", "origin", &remote]);
    h.run("git".into(), &["push", "origin", "HEAD:main"], &[], "")
        .has("push to protected branch main");
    h.run(
        "git".into(),
        &["push", "-q", "origin", "HEAD:refs/heads/feat/PROJ-1-x"],
        &[],
        "",
    )
    .code(0);
}

#[test]
fn a_missing_or_corrupt_binary_blocks_until_setup_repairs_it() {
    let h = hooked(json!({}), &[]);
    h.install(&["--write"]).code(0);
    let binary = h.cached();
    let good = std::fs::read(&binary).unwrap();
    // A checkout with CRLF line endings must still work.
    h.0.write(LOCK, h.0.read(LOCK).replace('\n', "\r\n"));
    h.commit("PROJ-1: crlf").code(0);

    std::fs::write(&binary, "corrupt").unwrap();
    h.commit("PROJ-1: x")
        .code(1)
        .has("does not match its checksum")
        .has("sh \".delivery/hooks/dt.sh\" setup");
    std::fs::remove_file(&binary).unwrap();
    h.commit("PROJ-1: x")
        .code(1)
        .has("is not set up on this machine");

    let server = Server::start();
    let version = env!("CARGO_PKG_VERSION");
    let file = format!(
        "/v{version}/dt-{}{}",
        target(&h),
        std::env::consts::EXE_SUFFIX
    );
    let base = server.url();
    let env = [("DT_RELEASE_BASE", base.as_str())];
    h.launcher(&["setup"], &env).code(1).has("cannot download");
    server.route(&file, 200, b"something else");
    h.launcher(&["setup"], &env)
        .code(1)
        .has("does not have the checksum pinned");
    assert!(!binary.exists());
    server.route(&file, 200, &good);
    h.launcher(&["setup"], &env).code(0).has("is ready");
    h.commit("PROJ-1: repaired").code(0);
    let downloads = server.count();
    h.launcher(&["setup"], &env).code(0);
    assert_eq!(server.count(), downloads);
}

#[test]
fn a_broken_lock_blocks() {
    let h = hooked(json!({}), &[]);
    h.install(&["--write"]).code(0);
    h.0.write(LOCK, "version 1.0.0\nrepo x\n");
    h.commit("PROJ-1: x").code(1).has("pins no checksum for ");
    std::fs::remove_file(h.0.path(LOCK)).unwrap();
    h.commit("PROJ-1: x").code(1).has("dt.lock is missing");
}

#[test]
fn a_pin_moves_only_with_upgrade_and_keeps_other_platforms() {
    let h = hooked(json!({}), &[]);
    h.install(&["--write"]).code(0);
    let (own, target) = (h.0.read(LOCK), target(&h));
    let other = if target == "linux-arm64" {
        "macos-x64"
    } else {
        "linux-arm64"
    };
    let sum = own.lines().last().unwrap().rsplit(' ').next().unwrap();
    let same_version = own.replace(sum, "0000") + &format!("sha256 {other} 1111\n");
    h.0.write(LOCK, &same_version);
    h.0.write(".delivery/hooks/dt.sh", "# edited\n");
    h.install(&["--write"])
        .has("KEEP .delivery/hooks/dt.lock (pins dt ")
        .has("KEEP .delivery/hooks/dt.sh");
    assert_eq!(h.0.read(LOCK), same_version);
    h.install(&["--upgrade"])
        .has("UPGRADE .delivery/hooks/dt.lock");
    assert_eq!(h.0.read(LOCK), same_version);
    h.install(&["--upgrade", "--write"])
        .has("UPGRADED .delivery/hooks/dt.sh");
    assert!(h.0.read(LOCK).contains(sum) && h.0.read(LOCK).contains("1111"));
    h.0.write(
        LOCK,
        format!("version 0.0.1\nrepo x\nsha256 {other} 1111\n"),
    );
    h.install(&["--upgrade", "--write"]).code(0);
    assert_eq!(h.0.read(LOCK), own);
}

#[test]
fn an_existing_hook_is_kept_until_merge() {
    let h = hooked(
        json!({"guards":{"gitHooks":["commit-msg"]}}),
        &[(".husky/commit-msg", "npx commitlint --edit \"$1\"\n\n")],
    );
    h.install(&["--write"])
        .line("HOOKS PARTIAL (3 written, 1 need a decision)")
        .has("OVERLAP .husky/commit-msg");
    assert!(!h.0.read(".husky/commit-msg").contains("dt.sh"));
    h.install(&["--write", "--merge"])
        .line("HOOKS DONE (1 written)");
    assert_eq!(
        h.0.read(".husky/commit-msg"),
        "npx commitlint --edit \"$1\"\nsh \".delivery/hooks/dt.sh\" hook commit-msg \"$1\"\n"
    );
    h.install(&["--write", "--merge", "--guards", "commit-msg, pre-push"])
        .has("WIRED .husky/commit-msg")
        .has("CREATED .husky/pre-push (husky)");
}

#[test]
fn old_node_hooks_are_replaced_only_with_upgrade() {
    let settings = json!({"hooks":{"Stop":[{"hooks":[{"type":"command","command":"own"},{"type":"command","command":"node \"$CLAUDE_PROJECT_DIR/.delivery/hooks/claude/verify-on-stop.mjs\"","timeout":600}]}]}});
    let h = hooked(
        json!({"guards":{"gitHooks":["commit-msg","pre-push"]}}),
        &[
            (
                ".husky/commit-msg",
                "echo own\nnode \".delivery/hooks/git/commit-msg.mjs\" \"$1\"\necho after\n",
            ),
            (
                ".husky/pre-push",
                "FOO=1 node .delivery/hooks/git/pre-push.mjs\n",
            ),
            (".delivery/hooks/git/commit-msg.mjs", "x"),
            (".claude/settings.json", &settings.to_string()),
        ],
    );
    let args = ["--write", "--agent-hooks", "claude"];
    h.install(&args)
        .has("LEGACY .husky/commit-msg")
        .has("LEGACY .claude/settings.json Stop")
        .has("3 need a decision");
    h.install(&[&args[..], &["--upgrade"]].concat())
        .has("REPLACED the Node.js line of .husky/commit-msg")
        .has("in an edited line; replace that line by hand")
        .has("NOTE old Node.js hooks, not used by dt; delete them once nothing runs them: .delivery/hooks/git/commit-msg.mjs");
    assert_eq!(
        h.0.read(".husky/commit-msg"),
        "echo own\nsh \".delivery/hooks/dt.sh\" hook commit-msg \"$1\"\necho after\n"
    );
    assert!(h.0.exists(".delivery/hooks/git/commit-msg.mjs"));
    let stop = &h.0.json(".claude/settings.json")["hooks"]["Stop"];
    assert_eq!(stop.as_array().unwrap().len(), 1);
    assert_eq!(stop[0]["hooks"][0]["command"], "own");
    assert_eq!(
        stop[0]["hooks"][1]["command"],
        "sh \"$CLAUDE_PROJECT_DIR/.delivery/hooks/dt.sh\" hook verify-on-stop"
    );
}

#[test]
fn hook_manager_configs_are_edited_by_hand() {
    let config = json!({"guards":{"gitHooks":["commit-msg","pre-push"]}});
    let h = hooked(config.clone(), &[("lefthook.yml", "x: 1\n")]);
    h.install(&["--write"])
        .has("MANUAL lefthook.yml")
        .line("      run: sh \".delivery/hooks/dt.sh\" hook commit-msg {1}")
        .line("      use_stdin: true")
        .has("HOOKS PARTIAL (3 written, 1 ");
    assert_eq!(h.0.read("lefthook.yml"), "x: 1\n");
    h.0.write(
        "lefthook.yml",
        "run: sh \".delivery/hooks/dt.sh\" hook commit-msg {1}\n",
    );
    h.install(&["--write"])
        .line("WIRED lefthook.yml commit-msg")
        .lacks("delivery-commit-msg")
        .has("delivery-pre-push");

    let h = hooked(config, &[(".pre-commit-config.yaml", "")]);
    h.install(&[])
        .line("        entry: sh \".delivery/hooks/dt.sh\" hook pre-push")
        .line("        pass_filenames: false")
        .line("        pass_filenames: true");
}

#[test]
fn claude_hooks_join_the_settings_and_run() {
    let h = hooked(
        json!({"guards":{"gitHooks":[]},"commands":{"lintFiles":"echo bad&& exit 1"}}),
        &[
            (
                ".claude/settings.json",
                r#"{"model":"x","hooks":{"Stop":[{"hooks":[{"command":"own"}]}]}}"#,
            ),
            ("a.js", "x"),
        ],
    );
    h.install(&["--write", "--agent-hooks", "claude,codex"])
        .has("SKIP codex agent hooks are not supported")
        .has("ADDED .claude/settings.json PostToolUse")
        .has("OVERLAP .claude/settings.json Stop: the project already runs own");
    h.install(&["--write", "--merge", "--agent-hooks", "claude"])
        .line("HOOKS DONE (1 written)");
    let settings = h.0.json(".claude/settings.json");
    assert_eq!(
        (
            &settings["model"],
            settings["hooks"]["Stop"].as_array().unwrap().len()
        ),
        (&json!("x"), 2)
    );
    assert_eq!(
        settings["hooks"]["PostToolUse"][0]["matcher"],
        "Edit|Write|MultiEdit"
    );

    let root = posix(&h.0.root);
    let env = [("CLAUDE_PROJECT_DIR", root.as_str())];
    let session = format!(
        "launcher/{}",
        h.0.root
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
    );
    let fire = |event: &str, input: Value| {
        let command = settings["hooks"][event].as_array().unwrap().last().unwrap()["hooks"][0]
            ["command"]
            .as_str()
            .unwrap();
        h.run(sh(), &["-c", command], &env, &input.to_string())
    };
    fire(
        "PostToolUse",
        json!({"session_id":session,"tool_input":{"file_path":h.0.path("a.js")}}),
    )
    .code(0);
    fire("Stop", json!({"session_id":session}))
        .code(2)
        .has("## lint\nbad");
    fire(
        "Stop",
        json!({"session_id":session,"stop_hook_active":true}),
    )
    .code(0);
}

#[test]
fn the_hook_folder_follows_git_and_the_config() {
    let h = hooked(
        json!({"paths":{"hooks":"tools/hooks/"},"guards":{"gitHooks":["pre-commit"]}}),
        &[],
    );
    h.0.git(&["config", "core.hooksPath", "my hooks"]);
    h.install(&["--write"])
        .has("CREATED my hooks/pre-commit (git): sh \"tools/hooks/dt.sh\" hook pre-commit");
    h.0.write(".env", "A=1");
    h.0.git(&["add", "-f", ".env"]);
    h.commit("PROJ-1: secret")
        .code(1)
        .has("secret file staged: .env");
    assert!(!h.0.exists(HOOKS));
}

#[test]
fn bad_requests_write_nothing() {
    let h = hooked(json!({}), &[]);
    h.install(&["--write", "--guards", "post-merge"])
        .code(2)
        .has("unknown git hook(s): post-merge");
    assert!(!h.0.exists(HOOKS));
    let bare = Hooked(Project::bare(&[("delivery.config.json", "{}")]));
    bare.install(&["--write"])
        .code(2)
        .has("not a git repository");
    assert!(!bare.0.exists(".git"));
}
