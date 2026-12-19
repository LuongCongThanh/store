//! Throwaway projects, a runner for `dt`, and golden files.
//!
//! The golden files under `tests/golden/` were recorded from the retired JavaScript commands, so they are the
//! compatibility contract. `DT_BLESS=1 cargo test` rewrites them: review the diff, every change is a change users see.
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};
use tempfile::TempDir;

pub const KEY: [&str; 2] = ["--key", "PROJ-1"];
pub const STATE: &str = ".delivery/proj-1/state.json";
pub const SPEC_FILE: &str = "docs/tickets/PROJ-1/PROJ-1-spec.md";
pub const SPEC: &str = include_str!("fixtures/spec.md");
pub const JWT: &str =
    "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";

pub fn skill() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}
pub fn posix(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

pub fn merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in b {
                a.insert(k, v);
            }
        }
        (a, b) => *a = b,
    }
}
/// A healthy ticket in plan, with top-level fields replaced by `over`.
pub fn state(over: Value) -> String {
    let mut s = json!({
        "key": "PROJ-1", "title": "Demo ticket", "type": "story", "phase": "plan", "mode": "lite",
        "branch": "feat/PROJ-1-demo", "next": "write the plan", "gates": {"g1": null, "g2": null},
        "slices": [], "blocked": [], "commits": [], "sources": {}
    });
    merge(&mut s, over);
    pretty(&s)
}
pub fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap() + "\n"
}

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}
impl Run {
    fn from(o: Output) -> Self {
        Self {
            code: o.status.code().expect("exit code"),
            stdout: String::from_utf8(o.stdout).expect("UTF-8 stdout"),
            stderr: String::from_utf8(o.stderr).expect("UTF-8 stderr"),
        }
    }
    pub fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
    #[track_caller]
    pub fn code(&self, want: i32) -> &Self {
        assert_eq!(self.code, want, "{}", self.all());
        self
    }
    #[track_caller]
    pub fn has(&self, text: &str) -> &Self {
        assert!(
            self.all().contains(text),
            "missing {text:?} in\n{}",
            self.all()
        );
        self
    }
    #[track_caller]
    pub fn lacks(&self, text: &str) -> &Self {
        assert!(
            !self.all().contains(text),
            "unexpected {text:?} in\n{}",
            self.all()
        );
        self
    }
    #[track_caller]
    pub fn line(&self, text: &str) -> &Self {
        assert!(
            self.all().lines().any(|l| l == text),
            "missing line {text:?} in\n{}",
            self.all()
        );
        self
    }
}

/// Commands must not see the agent session that runs the tests, and commits need fixed dates for stable ids.
fn clean(command: &mut Command) -> &mut Command {
    let agent =
        Regex::new("(?i)^(DT_|CODEX_|CLAUDECODE|CLAUDE_|COPILOT_|GITHUB_COPILOT|GIT_)").unwrap();
    for (k, _) in std::env::vars_os() {
        if agent.is_match(&k.to_string_lossy()) {
            command.env_remove(k);
        }
    }
    command
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
}

pub struct Project {
    _dir: TempDir,
    pub root: PathBuf,
}
impl Project {
    /// A folder whose path has spaces and accents, like many Windows home folders.
    pub fn bare(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join("dự án");
        let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
        fs::create_dir(&root).unwrap();
        let p = Self { _dir: dir, root };
        for (f, text) in files {
            p.write(f, text);
        }
        p
    }
    pub fn uncommitted(config: Value, files: &[(&str, &str)]) -> Self {
        let p = Self::bare(files);
        if !config.is_null() {
            p.write("delivery.config.json", pretty(&config));
        }
        p.git(&["init", "-q", "-b", "main"]);
        for (k, v) in [
            ("user.email", "test@example.com"),
            ("user.name", "Test"),
            ("commit.gpgsign", "false"),
            ("core.autocrlf", "false"),
            ("core.hooksPath", ".git/hooks"),
        ] {
            p.git(&["config", k, v]);
        }
        p
    }
    /// A git project with one commit on `main`. `Value::Null` leaves the config file out.
    pub fn new(config: Value, files: &[(&str, &str)]) -> Self {
        let p = Self::uncommitted(config, files);
        p.commit("init");
        p
    }
    pub fn path(&self, file: &str) -> PathBuf {
        self.root.join(file)
    }
    pub fn write(&self, file: &str, text: impl AsRef<[u8]>) {
        let path = self.path(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    }
    pub fn json(&self, file: &str) -> Value {
        serde_json::from_str(&self.read(file)).unwrap()
    }
    pub fn exists(&self, file: &str) -> bool {
        self.path(file).exists()
    }
    pub fn try_git(&self, args: &[&str]) -> Run {
        Run::from(
            clean(Command::new("git").args(args).current_dir(&self.root))
                .output()
                .unwrap(),
        )
    }
    #[track_caller]
    pub fn git(&self, args: &[&str]) -> String {
        let r = self.try_git(args);
        assert_eq!(r.code, 0, "git {args:?}: {}", r.all());
        r.stdout.trim_end().into()
    }
    pub fn commit(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }
    pub fn dt(&self, args: &[&str]) -> Run {
        self.dt_env(args, &[])
    }
    pub fn dt_env(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        self.command(dt_command(args), env, "")
    }
    /// Run any program in the project with a clean environment, its own home folder and `input` on stdin.
    pub fn command(&self, command: Command, env: &[(&str, &str)], input: &str) -> Run {
        self.command_in("", command, env, input)
    }
    pub fn command_in(
        &self,
        dir: &str,
        mut command: Command,
        env: &[(&str, &str)],
        input: &str,
    ) -> Run {
        clean(&mut command)
            .current_dir(self.path(dir))
            .env("DT_HOME", self.path("home"))
            .env("GIT_OPTIONAL_LOCKS", "0")
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        // A command that never reads stdin closes it first; that is not a failure.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        Run::from(child.wait_with_output().unwrap())
    }
    /// Every file outside `.git`, plus the index.
    pub fn snapshot(&self) -> BTreeMap<String, String> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
            for entry in fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                let name = posix(path.strip_prefix(root).unwrap());
                if name == ".git" {
                    continue;
                }
                if path.is_dir() {
                    walk(root, &path, out)
                } else {
                    let bytes = fs::read(&path).unwrap();
                    let text = String::from_utf8(bytes)
                        .unwrap_or_else(|e| format!("bytes {:?}\n", e.as_bytes()));
                    out.insert(name, text);
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.root, &self.root, &mut out);
        if self.exists(".git") {
            out.insert(
                "(index)".into(),
                self.git(&["-c", "core.quotePath=false", "ls-files", "--stage"]),
            );
        }
        out
    }
}

fn dt_command(args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_dt"));
    c.args(args);
    c
}

fn normalize(p: &Project, text: &str) -> String {
    let mut s = text.replace('\r', "");
    let tmp = posix(&std::env::temp_dir());
    for (from, to) in [(&p.root, "<project>"), (&skill(), "<skill>")] {
        s = s
            .replace(&from.display().to_string(), to)
            .replace(&posix(from), to);
    }
    s = s.replace(tmp.trim_end_matches('/'), "<tmp>");
    // A gate is dated on the day it is approved; yesterday, when midnight passed since.
    let now = chrono::Utc::now();
    for day in [now, now - chrono::Duration::days(1)] {
        s = s.replace(&format!("\": \"{}\"", day.format("%F")), "\": \"<today>\"");
    }
    for (pattern, to) in [
        (r#"(?m)^DT ".*"$"#, "DT <prefix>"),
        (r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z", "<time>"),
        (r"\(\d+\.\d s\)", "(<seconds> s)"),
        (r"\| \d+\.\d s \|", "| <seconds> s |"),
        (r"started \d+ min ago", "started <n> min ago"),
        (
            r#"(?s)"agentsOnMachine": \[.*?\]"#,
            "\"agentsOnMachine\": <agents>",
        ),
        (
            r"AGENTS on this machine: .*",
            "AGENTS on this machine: <agents>",
        ),
        (
            r#""skillVersion": "[^"]*""#,
            "\"skillVersion\": \"<version>\"",
        ),
        (
            r"SCAN delivering-tickets \S+;",
            "SCAN delivering-tickets <version>;",
        ),
    ] {
        s = Regex::new(pattern)
            .unwrap()
            .replace_all(&s, to)
            .into_owned();
    }
    // The separators of a path inside the project depend on the system.
    Regex::new(r"<project>\\\S*")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| c[0].replace('\\', "/"))
        .into_owned()
}

/// Run `dt` and compare exit code, both streams and every changed file with `tests/golden/<name>.txt`.
#[track_caller]
pub fn golden(name: &str, p: &Project, args: &[&str]) {
    golden_env(name, p, args, &[], "")
}
#[track_caller]
pub fn golden_env(name: &str, p: &Project, args: &[&str], env: &[(&str, &str)], input: &str) {
    let before = p.snapshot();
    let r = p.command(dt_command(args), env, input);
    let after = p.snapshot();
    let mut text = format!(
        "$ dt {}\nexit {}\n--- stdout\n{}--- stderr\n{}",
        args.join(" "),
        r.code,
        r.stdout,
        r.stderr
    );
    for (file, body) in &after {
        if before.get(file) != Some(body) {
            text += &format!("--- wrote {file}\n{body}");
            if !body.ends_with('\n') {
                text += "\n(no newline)\n"
            }
        }
    }
    for file in before.keys().filter(|f| !after.contains_key(*f)) {
        text += &format!("--- removed {file}\n");
    }
    let text = normalize(p, &text);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/golden/{name}.txt"));
    if std::env::var_os("DT_BLESS").is_some() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        return;
    }
    let want = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("no golden file {}; got\n{text}", path.display()))
        .replace('\r', "");
    assert!(
        want == text,
        "{name} differs from its golden file\n=== want\n{want}\n=== got\n{text}"
    );
}
