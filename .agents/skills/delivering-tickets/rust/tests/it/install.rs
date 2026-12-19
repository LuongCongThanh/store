//! Installing the skill and its companions, with fake agents, a fake `npx` and a local companion repository.
use crate::common::*;
use serde_json::json;
use std::{fs, path::PathBuf, process::Command};

const TABLE: &str = "# Companion skills\n\n| Skill | Phase |\n| --- | --- |\n| `alpha` | 1 |\n| `beta` | 2 |\n\n## Reviewed, not used\n\n`old-one`.\n";
const CLONE: &str = "home/.agents/companions/mattpocock-skills";
const LOCK: &str = "home/.agents/.skill-lock.json";

/// A skill copy, a home folder and a PATH with only git, the shell and the fake programs.
pub struct Machine(pub Project);
fn skill_file(name: &str) -> String {
    format!("---\nname: {name}\n---\n")
}
pub fn machine(agents: &[&str]) -> Machine {
    let p = Project::bare(&[
        ("skill/SKILL.md", "---\nname: delivering-tickets\n---\n"),
        ("skill/reference/companion-skills.md", TABLE),
        ("home/x", ""),
    ]);
    for agent in agents {
        program(&p, agent, "exit 0");
    }
    let log = posix(&p.path("npx.log"));
    let code = if cfg!(windows) {
        format!("echo %*>>\"{log}\"\r\nif exist \"{log}.fail\" exit /b 1")
    } else {
        format!("echo \"$*\" >>\"{log}\"; [ ! -e \"{log}.fail\" ]")
    };
    program(&p, "npx", &code);
    for skill in ["alpha", "beta", "gamma", "old-one"] {
        p.write(
            &format!("collection/skills/group/{skill}/SKILL.md"),
            skill_file(skill),
        );
    }
    let m = Machine(p);
    m.in_collection(&["init", "-q", "-b", "main"]);
    m.publish();
    m
}
pub fn program(p: &Project, name: &str, body: &str) {
    if cfg!(windows) {
        return p.write(
            &format!("bin/{name}.cmd"),
            format!("@echo off\r\n{body}\r\n"),
        );
    }
    p.write(&format!("bin/{name}"), format!("#!/bin/sh\n{body}\n"));
    let path = p.path(&format!("bin/{name}")).display().to_string();
    assert!(Command::new("chmod")
        .args(["+x", &path])
        .status()
        .unwrap()
        .success());
}
impl Machine {
    fn in_collection(&self, args: &[&str]) {
        let mut c = Command::new("git");
        c.args([
            "-C",
            "collection",
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=none",
        ])
        .args(args);
        self.0.command(c, &[], "").code(0);
    }
    fn publish(&self) {
        self.in_collection(&["add", "-A"]);
        self.in_collection(&["commit", "-q", "-m", "skills"]);
    }
    fn install(&self, args: &[&str]) -> Run {
        let path = std::env::var_os("PATH").unwrap();
        let git = std::env::split_paths(&path)
            .find(|d| {
                d.join(format!("git{}", std::env::consts::EXE_SUFFIX))
                    .is_file()
            })
            .unwrap();
        let mut dirs = vec![self.0.path("bin"), git];
        dirs.extend(
            ["/usr/bin", "/bin"]
                .iter()
                .filter(|_| !cfg!(windows))
                .map(PathBuf::from),
        );
        let path = std::env::join_paths(dirs).unwrap().into_string().unwrap();
        let (skill, repo) = (
            posix(&self.0.path("skill")),
            posix(&self.0.path("collection")),
        );
        self.0.dt_env(
            &[&["install"], args].concat(),
            &[
                ("PATH", &path),
                ("DT_SKILL_ROOT", &skill),
                ("DT_COMPANIONS_REPO", &repo),
            ],
        )
    }
    fn npx_calls(&self) -> String {
        let log = fs::read_to_string(self.0.path("npx.log")).unwrap_or_default();
        log.lines().map(|l| l.trim().to_string() + "\n").collect()
    }
    fn npx_lock(&self, names: &[&str]) {
        let skills: serde_json::Map<_, _> = names
            .iter()
            .map(|n| (n.to_string(), json!({"source":"mattpocock/skills"})))
            .chain([("other".into(), json!({"source":"someone/else"}))])
            .collect();
        self.0.write(LOCK, json!({"skills": skills}).to_string());
    }
    fn home_skill(&self, dir: &str, name: &str) {
        self.0
            .write(&format!("home/{dir}/{name}/SKILL.md"), skill_file(name));
    }
    pub fn linked_to(&self, link: &str, target: &str) -> bool {
        self.0.path(link).canonicalize().ok() == Some(self.0.path(target).canonicalize().unwrap())
    }
}

#[test]
fn a_fresh_machine_links_the_skill_and_git_companions() {
    let m = machine(&["claude", "codex", "copilot"]);
    m.install(&["--check"])
        .code(1)
        .line("SKILL MISSING claude")
        .has("COMPANION UNVERIFIED")
        .lacks("WOULD");
    let plan = m.install(&[]);
    plan.code(0)
        .line("SCOPE global")
        .has("AGENTS on this machine: claude, codex, copilot")
        .has("WOULD RUN git clone")
        .has("WOULD LINK")
        .has("PLAN only: rerun with --apply");
    assert!(!m.0.exists("home/.agents") && !m.0.exists("home/.claude"));

    m.install(&["--apply"])
        .code(0)
        .has("RUN git clone")
        .lacks("PLAN only")
        .line("COMPANIONS OK (2) (claude)")
        .line("COMPANIONS OK (2) (copilot)");
    for dir in ["home/.claude/skills", "home/.agents/skills"] {
        assert!(
            m.linked_to(&format!("{dir}/delivering-tickets"), "skill"),
            "{dir}"
        );
        assert!(
            m.linked_to(
                &format!("{dir}/alpha"),
                &format!("{CLONE}/skills/group/alpha")
            ),
            "{dir}"
        );
        assert!(
            !m.0.exists(&format!("{dir}/gamma")),
            "only the companions of the flow are linked"
        );
    }
    m.install(&["--check"]).code(0).line("SKILL OK copilot");
    m.install(&["--companions"])
        .has("WOULD RUN git -C")
        .lacks("SKILL ")
        .has("NEW IN COLLECTION gamma: propose a phase");
    assert_eq!(m.npx_calls(), "");
}

#[test]
fn git_companions_are_updated_and_follow_a_move() {
    let m = machine(&["claude"]);
    m.install(&["--apply"]).code(0);
    m.0.write(
        "skill/reference/companion-skills.md",
        TABLE.replace("| `beta` | 2 |", "| `beta` | 2 |\n| `delta` | 3 |"),
    );
    m.0.write(
        "collection/skills/group/delta/SKILL.md",
        skill_file("delta"),
    );
    fs::rename(
        m.0.path("collection/skills/group/beta"),
        m.0.path("collection/skills/beta"),
    )
    .unwrap();
    m.publish();
    m.install(&["--apply", "--companions"])
        .code(0)
        .line("COMPANIONS OK (3) (claude)");
    assert!(m.linked_to("home/.claude/skills/beta", &format!("{CLONE}/skills/beta")));

    fs::remove_dir_all(m.0.path("collection/skills/beta")).unwrap();
    m.publish();
    m.install(&["--apply", "--companions"])
        .code(0)
        .line("NOT IN COLLECTION beta")
        .line("COMPANION MISSING beta (claude)");
}

#[test]
fn a_failed_update_is_reported_and_never_switches_method() {
    let m = machine(&["claude"]);
    m.install(&["--apply"]).code(0);
    fs::rename(m.0.path("collection"), m.0.path("gone")).unwrap();
    m.install(&["--apply"]).code(1).has("FAILED git -C");
    assert_eq!(m.npx_calls(), "");

    let m = machine(&["claude"]);
    m.npx_lock(&["alpha"]);
    m.0.write("npx.log.fail", "");
    m.install(&["--apply"])
        .code(1)
        .line("FAILED npx -y skills update");
    assert_eq!(m.npx_calls(), "-y skills update\n");
    assert!(!m.0.exists(CLONE));
}

#[test]
fn npx_companions_keep_their_method() {
    let m = machine(&["claude", "codex", "copilot"]);
    m.npx_lock(&["alpha", "beta", "gamma"]);
    m.home_skill(".agents/skills", "alpha");
    m.home_skill(".agents/skills", "beta");
    m.home_skill(".claude/skills", "alpha");
    m.install(&["--apply", "--companions"])
        .code(0)
        .has("COMPANION MISSING beta (claude)")
        .has("NEW IN COLLECTION gamma:");
    assert_eq!(
        m.npx_calls(),
        "-y skills update\n-y skills add mattpocock/skills -g -a claude-code -y\n"
    );
    assert!(!m.0.exists(CLONE));
}

#[test]
fn npx_is_used_for_a_fresh_install_only_on_request() {
    let m = machine(&["claude", "copilot"]);
    m.home_skill(".claude/skills", "x");
    m.home_skill(".agents/skills", "x");
    m.install(&["--npx"]).code(0).line(
        "WOULD RUN npx -y skills add mattpocock/skills -g -a claude-code -a github-copilot -y",
    );
    assert_eq!(m.npx_calls(), "");
    m.install(&["--apply"]).code(0);
    m.install(&["--apply", "--npx"])
        .code(2)
        .has("companions are managed by git in ");
}

#[test]
fn two_managers_are_ambiguous_and_nothing_is_changed() {
    let m = machine(&["claude"]);
    m.install(&["--apply"]).code(0);
    m.npx_lock(&["beta", "alpha"]);
    m.install(&["--apply", "--companions"])
        .code(0)
        .has("AMBIGUOUS companions: ")
        .has("lists alpha, beta")
        .lacks("RUN ");
}

#[test]
fn a_plugin_that_has_every_companion_is_reused() {
    let m = machine(&["claude"]);
    m.0.write(
        "home/.claude/plugins/installed_plugins.json",
        r#"{"plugins":{"mattpocock-skills@x":[]}}"#,
    );
    for name in ["alpha", "beta"] {
        m.0.write(
            &format!("home/.claude/plugins/cache/p/{name}/SKILL.md"),
            format!("---\nname: mattpocock-skills:{name}\n---\n"),
        );
    }
    m.install(&["--apply"])
        .code(0)
        .line("COMPANIONS OK (2) (claude)")
        .lacks("git clone")
        .lacks("DUPLICATE");
    assert!(!m.0.exists(CLONE));
    m.npx_lock(&["alpha"]);
    m.home_skill(".claude/skills", "alpha");
    m.install(&[])
        .has("DUPLICATE claude: the mattpocock/skills plugin (mattpocock-skills@x)");
}

#[test]
fn conflicts_are_left_alone() {
    let m = machine(&["claude"]);
    m.home_skill(".claude/skills", "delivering-tickets");
    m.0.write("home/.claude/skills/alpha/notes.txt", "mine");
    m.install(&["--apply"])
        .code(0)
        .has("SKILL CONFLICT claude: ")
        .has("is not the skill alpha; move it aside first")
        .line("COMPANION MISSING alpha (claude)");
    assert_eq!(m.0.read("home/.claude/skills/alpha/notes.txt"), "mine");
    m.install(&["--check"]).code(1);
}

#[test]
fn a_project_install_stays_in_the_project() {
    let m = machine(&["claude", "codex"]);
    m.0.git(&["init", "-q", "app"]);
    m.install(&["--project", "--dir", "app", "--apply"])
        .code(0)
        .has("SCOPE project ")
        .has("NOTE not git-ignored: .agents/companions/mattpocock-skills, .agents/skills/alpha, ");
    assert!(m.linked_to("app/.claude/skills/delivering-tickets", "skill"));
    assert!(m.linked_to(
        "app/.claude/skills/beta",
        "app/.agents/companions/mattpocock-skills/skills/group/beta"
    ));
    assert!(!m.0.exists("home/.agents") && !m.0.exists("home/.claude"));
    m.0.write("app/.gitignore", ".agents/\n.claude/\n");
    m.install(&["--project", "--dir", "app"])
        .code(0)
        .lacks("NOTE");

    // Companions of the user level are enough for a project.
    m.0.git(&["init", "-q", "second"]);
    m.install(&["--apply"]).code(0);
    m.install(&["--project", "--dir", "second", "--apply"])
        .code(0)
        .lacks("git clone");
    assert!(!m.0.exists("second/.agents/companions"));
}

#[test]
fn bad_options() {
    let m = machine(&[]);
    m.install(&["--dir", "app"])
        .code(2)
        .has("--dir needs --project");
    m.install(&["--project", "--dir", "nope"])
        .code(2)
        .has("project folder not found: nope");
    m.install(&["--apply"])
        .code(0)
        .line("AGENTS on this machine: none found on PATH");
}
