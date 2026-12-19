//! `install.sh`, `install.ps1` and `dt update`, from clone to linked skill, with a local repository and a local release
//! server.
use crate::{
    common::*,
    install::{machine, program, Machine},
    install_hooks::sh,
    server::Server,
};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, process::Command};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE: &str = std::env::consts::EXE_SUFFIX;
const DEST: &str = "home/.agents/skills/delivering-tickets";

#[derive(Clone, Copy)]
enum Script {
    Bash,
    /// The program: Windows PowerShell or PowerShell 7.
    PowerShell(&'static str),
}
fn scripts() -> Vec<Script> {
    let mut all = vec![Script::Bash];
    if cfg!(windows) {
        all.push(Script::PowerShell("powershell"));
        if Command::new("pwsh").arg("-Version").output().is_ok() {
            all.push(Script::PowerShell("pwsh"));
        }
    }
    all
}
fn asset() -> String {
    let arm = std::env::var("PROCESSOR_IDENTIFIER").is_ok_and(|v| v.starts_with("ARM"));
    let cpu = if arm || cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    format!("dt-{}-{cpu}{EXE}", std::env::consts::OS)
}
fn dt() -> Vec<u8> {
    std::fs::read(env!("CARGO_BIN_EXE_dt")).unwrap()
}

/// The skill as a repository to clone, a release server, and a PATH without agents or cargo of the host.
struct Release {
    m: Machine,
    server: Server,
    script: Script,
}
fn release(script: Script) -> Release {
    let m = machine(&["claude"]);
    m.0.write(
        "skill/SKILL.md",
        format!("---\nname: delivering-tickets\nversion: {VERSION}\n---\n"),
    );
    m.0.write("skill/rust/Cargo.toml", "");
    for name in ["install.sh", "install.ps1"] {
        let text = std::fs::read(skill().join(name)).unwrap();
        m.0.write(&format!("skill/{name}"), text);
    }
    let r = Release {
        m,
        server: Server::start(),
        script,
    };
    r.git(&["init", "-q", "-b", "main"]);
    r.commit();
    r.tag(VERSION);
    r
}
impl Release {
    fn git(&self, args: &[&str]) {
        self.m.0.git(&[&["-C", "skill"], args].concat());
    }
    fn commit(&self) {
        self.git(&["add", "-A"]);
        let user = ["-c", "user.name=T", "-c", "user.email=t@example.com"];
        let commit = ["-c", "commit.gpgsign=false", "commit", "-q", "-m", "x"];
        self.git(&[&user[..], &commit].concat());
    }
    /// The tag of a version, and the server's answer to which release is the latest.
    fn tag(&self, version: &str) {
        self.git(&["tag", &format!("v{version}")]);
        self.server.route("/latest", 200, format!("v{version}\n"));
    }
    fn publish(&self, binary: &[u8], listed: &[u8]) {
        self.publish_as(VERSION, binary, listed);
    }
    fn publish_as(&self, version: &str, binary: &[u8], listed: &[u8]) {
        let sum = format!("{:x}", Sha256::digest(listed));
        let sums = format!("{}  dt-other-x64\n{sum}  {}\n", "0".repeat(64), asset());
        self.server
            .route(&format!("/v{version}/SHA256SUMS"), 200, sums);
        self.server
            .route(&format!("/v{version}/{}", asset()), 200, binary);
    }
    /// Commit a new version of the skill, with a file that only it has, and tag it.
    fn next(&self, version: &str) {
        self.m.0.write(
            "skill/SKILL.md",
            format!("---\nname: delivering-tickets\nversion: {version}\n---\n"),
        );
        self.m
            .0
            .write(&format!("skill/reference/{version}.md"), "new");
        self.commit();
        self.tag(version);
    }
    fn at(&self, version: &str) -> bool {
        self.m.0.exists(&format!("{DEST}/reference/{version}.md"))
    }
    fn skill_git(&self, args: &[&str]) -> String {
        self.m.0.git(&[&["-C", DEST], args].concat())
    }
    fn run(&self, project: Option<&str>, dry_run: bool) -> Run {
        self.run_ref("", project, dry_run)
    }
    /// The install script of this repository; `name` is DT_REF.
    fn run_ref(&self, name: &str, project: Option<&str>, dry_run: bool) -> Run {
        let c = match self.script {
            Script::Bash => {
                let mut c = Command::new(sh().with_file_name(format!("bash{EXE}")));
                c.arg(skill().join("install.sh"));
                if let Some(dir) = project {
                    c.args(["--project", "--dir", dir]);
                }
                if dry_run {
                    c.arg("--dry-run");
                }
                c
            }
            Script::PowerShell(program) => {
                let mut line = format!(
                    "[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); try {{ & '{}'",
                    skill().join("install.ps1").display()
                );
                if let Some(dir) = project {
                    line += &format!(" -Project -Dir '{dir}'");
                }
                if dry_run {
                    line += " -DryRun";
                }
                // PowerShell would break the line of an uncaught error at the console width.
                line += " } catch { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }";
                let mut c = Command::new(program);
                c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"])
                    .arg(line);
                c
            }
        };
        self.start(c, name)
    }
    /// The installed `dt update`.
    fn update(&self, args: &[&str]) -> Run {
        let mut c = Command::new(self.m.0.path(&format!("{DEST}/bin/dt{EXE}")));
        c.arg("update").args(args);
        self.start(c, "")
    }
    fn start(&self, mut c: Command, name: &str) -> Run {
        let hidden = |dir: &PathBuf| {
            ["cargo", "claude", "codex", "copilot"].iter().any(|name| {
                ["", ".exe", ".cmd"]
                    .iter()
                    .any(|ext| dir.join(format!("{name}{ext}")).is_file())
            })
        };
        let host = std::env::var_os("PATH").unwrap();
        let path = std::env::join_paths(
            [self.m.0.path("bin")]
                .into_iter()
                .chain(std::env::split_paths(&host).filter(|d| !hidden(d))),
        )
        .unwrap();
        c.env("PATH", path);
        let (repo, companions, base) = (
            posix(&self.m.0.path("skill")),
            posix(&self.m.0.path("collection")),
            self.server.url(),
        );
        self.m.0.command(
            c,
            &[
                ("DT_REPO", &repo),
                ("DT_COMPANIONS_REPO", &companions),
                ("DT_RELEASE_BASE", &base),
                ("DT_REF", name),
                ("FAKE_BUILD", env!("CARGO_BIN_EXE_dt")),
            ],
            "",
        )
    }
    fn installed(&self, dest: &str) -> Vec<u8> {
        std::fs::read(self.m.0.path(&format!("{dest}/bin/dt{EXE}"))).unwrap_or_default()
    }
}

#[test]
fn a_release_is_downloaded_verified_and_kept_until_it_changes() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        r.run(None, true)
            .code(0)
            .has("CLONE ")
            .has(&format!("DOWNLOAD {} {VERSION}", asset()))
            .has("DRY RUN (global)");
        assert!(!r.m.0.exists("home/.claude"));
        assert!(r.installed(DEST) == dt());

        let sums = r.m.0.read(&format!("{DEST}/bin/SHA256SUMS"));
        assert!(sums.contains(&asset()));
        r.run(None, false)
            .code(0)
            .has("KEEP ")
            .has(&format!("DT {VERSION} is up to date"))
            .has("DONE (global)");
        assert!(r
            .m
            .linked_to("home/.claude/skills/delivering-tickets", DEST));
        assert!(r.m.0.exists("home/.claude/skills/alpha"));

        r.m.0.write(&format!("{DEST}/bin/dt{EXE}"), "damaged");
        r.run(None, false).code(0).has("DOWNLOAD ");
        assert!(r.installed(DEST) == dt());
        let left = std::fs::read_dir(r.m.0.path(&format!("{DEST}/bin"))).unwrap();
        assert_eq!(left.count(), 2, "temporary files stayed behind");
    }
}

#[test]
fn a_bad_download_is_never_installed() {
    for script in scripts() {
        let r = release(script);
        program(&r.m.0, "cargo", "exit 0");
        r.publish(b"something else", &dt());
        r.run(None, false)
            .code(1)
            .has("does not match the checksum")
            .lacks("BUILD");
        assert!(r.installed(DEST).is_empty());
        assert!(!r.m.0.exists("home/.claude"));
        r.server
            .route(&format!("/v{VERSION}/SHA256SUMS"), 200, "nothing\n");
        r.run(None, false)
            .code(1)
            .has(&format!("has no {}", asset()));
        assert!(!r.m.0.exists(&format!("{DEST}/bin/SHA256SUMS")));
    }
}

#[test]
fn without_a_release_dt_is_built_or_the_install_stops() {
    for script in scripts() {
        let r = release(script);
        r.run(None, false).code(1).has("no Rust toolchain");
        assert!(!r.m.0.exists("home/.claude"));

        match script {
            Script::Bash => {
                let body = format!("#!/bin/sh\nfor last; do :; done\nmkdir -p \"$last/release\"\ncp \"$FAKE_BUILD\" \"$last/release/dt{EXE}\"\n");
                r.m.0.write("bin/cargo", body);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = std::fs::Permissions::from_mode(0o755);
                    std::fs::set_permissions(r.m.0.path("bin/cargo"), mode).unwrap();
                }
            }
            Script::PowerShell(_) => r.m.0.write(
                "bin/cargo.ps1",
                "$d = Join-Path $args[-1] 'release'; mkdir -Force $d | Out-Null; Copy-Item $env:FAKE_BUILD (Join-Path $d 'dt.exe'); exit 0\n",
            ),
        }
        r.m.0
            .write(&format!("{DEST}/bin/SHA256SUMS"), "of an older release\n");
        r.run(None, false).code(0).has("BUILD dt ").has("DONE");
        assert!(r.installed(DEST) == dt());
        assert!(!r.m.0.exists(&format!("{DEST}/bin/SHA256SUMS")));
    }
}

#[test]
fn a_project_install_and_a_folder_in_the_way() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        r.m.0.git(&["init", "-q", "app"]);
        r.run(Some("app"), false)
            .code(0)
            .has("SCOPE project ")
            .has("DONE (project)");
        let dest = "app/.agents/skills/delivering-tickets";
        assert!(r.m.linked_to("app/.claude/skills/delivering-tickets", dest));
        assert!(!r.m.0.exists("home/.agents") && !r.m.0.exists("home/.claude"));

        r.run(Some("gone"), false)
            .code(1)
            .has("project folder not found");
        r.m.0.write(&format!("{DEST}/mine.txt"), "mine");
        r.run(None, false).code(1).has("is not a git clone");
        assert_eq!(r.m.0.read(&format!("{DEST}/mine.txt")), "mine");
    }
}

const NEXT: &str = "99.0.0";

#[test]
fn an_update_goes_to_the_latest_release_and_never_back() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        // The way every copy was installed before releases: a clone of main.
        r.run_ref("main", None, false).code(0).has("(main)");
        assert_eq!(r.skill_git(&["branch", "--show-current"]), "main");

        // A commit on main is not a release.
        r.m.0.write("skill/reference/unreleased.md", "x");
        r.commit();
        r.run(None, false).code(0).has("KEEP ");
        assert!(!r.m.0.exists(&format!("{DEST}/reference/unreleased.md")));

        r.next(NEXT);
        r.publish_as(NEXT, &dt(), &dt());
        r.run(None, false)
            .code(0)
            .has(&format!("{VERSION} -> v{NEXT}"));
        assert!(r.at(NEXT));
        assert_eq!(r.skill_git(&["branch", "--show-current"]), "");

        // An older release is taken only when DT_REF names it.
        r.server.route("/latest", 200, format!("v{VERSION}"));
        r.run(None, false).code(0).has("KEEP ");
        assert!(r.at(NEXT));
        r.run_ref(&format!("v{VERSION}"), None, false).code(0);
        assert!(!r.at(NEXT));
        r.run_ref("main", None, false).code(0);
        assert!(r.at(NEXT));
        r.run_ref("nowhere", None, false)
            .code(1)
            .has("no branch or tag nowhere");
    }
}

#[test]
fn a_failed_update_leaves_the_old_version_working() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        r.run(None, false).code(0);
        let head = r.skill_git(&["rev-parse", "HEAD"]);
        let same = |r: &Release| {
            assert_eq!(r.skill_git(&["rev-parse", "HEAD"]), head);
            assert!(r.installed(DEST) == dt());
            let left = std::fs::read_dir(r.m.0.path(&format!("{DEST}/bin"))).unwrap();
            assert_eq!(left.count(), 2, "temporary files stayed behind");
        };

        r.next(NEXT);
        r.run(None, false).code(1).has("cannot download release");
        same(&r);
        r.publish_as(NEXT, b"something else", b"the real one");
        r.run(None, false)
            .code(1)
            .has("does not match the checksum");
        same(&r);
        r.server.route("/latest", 404, "");
        r.run(None, false)
            .code(1)
            .has("cannot find the latest release");
        same(&r);
    }
}

#[test]
fn work_in_the_skill_folder_stops_an_update() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        r.run_ref("main", None, false).code(0);
        r.next(NEXT);
        r.publish_as(NEXT, &dt(), &dt());
        let file = format!("{DEST}/SKILL.md");
        let stops = |why: &str| {
            let before = (r.skill_git(&["rev-parse", "HEAD"]), r.m.0.read(&file));
            r.run(None, false)
                .code(1)
                .has(why)
                .has("Nothing was changed");
            assert_eq!(
                before,
                (r.skill_git(&["rev-parse", "HEAD"]), r.m.0.read(&file))
            );
        };
        r.m.0.write(&file, r.m.0.read(&file) + "mine\n");
        stops("uncommitted changes");
        let user = ["-c", "user.name=T", "-c", "user.email=t@example.com"];
        let commit = ["-c", "commit.gpgsign=false", "commit", "-qam", "mine"];
        r.skill_git(&[&user[..], &commit].concat());
        stops("not pushed");
        r.skill_git(&["reset", "-q", "--hard", "origin/main"]);
        r.skill_git(&["switch", "-q", "-c", "feat/x"]);
        stops("is on branch feat/x");
        r.skill_git(&["switch", "-q", "main"]);
        // A file git does not know is no reason to stop.
        r.m.0.write(&format!("{DEST}/.vscode/settings.json"), "{}");
        r.run(None, false).code(0);
        assert!(r.at(NEXT) && r.m.0.exists(&format!("{DEST}/.vscode/settings.json")));
    }
}

#[test]
fn dt_update_replaces_the_dt_that_runs_it() {
    let r = release(Script::Bash);
    r.publish(&dt(), &dt());
    r.run(None, false).code(0);
    r.update(&["--check"]).code(0).line(&format!(
        "UP TO DATE {VERSION}: the latest release is {VERSION}"
    ));

    r.next(NEXT);
    r.update(&[]).code(1);
    assert!(!r.at(NEXT) && r.installed(DEST) == dt());
    // Any other bytes after the program still run, and show that the file was replaced.
    let new = [&dt()[..], b"new"].concat();
    r.publish_as(NEXT, &new, &new);
    r.update(&["--check"])
        .code(1)
        .line(&format!("UPDATE AVAILABLE {VERSION} -> {NEXT}"));
    assert!(!r.at(NEXT));
    r.update(&[]).code(0).has("UPDATE ").has("DONE (global)");
    assert!(r.at(NEXT) && r.installed(DEST) == new);
    // Windows cannot delete the program while it runs; the next update does.
    r.update(&[]).code(0).has("KEEP ");
    let left = std::fs::read_dir(r.m.0.path(&format!("{DEST}/bin"))).unwrap();
    assert_eq!(left.count(), 2, "the replaced dt stayed behind");

    r.server.route("/latest", 404, "");
    r.update(&["--check"])
        .code(2)
        .has("cannot find the latest release");
}

#[test]
fn dt_update_finds_the_install_of_its_scope() {
    let r = release(Script::Bash);
    r.publish(&dt(), &dt());
    r.m.0.git(&["init", "-q", "app"]);
    r.m.0
        .write("app/.delivery/hooks/dt.lock", "version 0.0.1\nrepo x\n");
    r.run(Some("app"), false)
        .code(0)
        .has("HOOKS of this project run dt 0.0.1");
    let own = "app/.agents/skills/delivering-tickets";
    let update = |args: &[&str]| {
        let mut c = Command::new(r.m.0.path(&format!("{own}/bin/dt{EXE}")));
        c.arg("update").args(args);
        r.start(c, "")
    };
    update(&[]).code(2).has("add --project");
    update(&["--dir", "app"])
        .code(2)
        .has("--dir needs --project");
    r.next(NEXT);
    r.publish_as(NEXT, &dt(), &dt());
    update(&["--project", "--dir", "app"])
        .code(0)
        .has("DONE (project)");
    assert!(r.m.0.exists(&format!("{own}/reference/{NEXT}.md")));
    assert!(!r.m.0.exists("home/.agents"));
}
