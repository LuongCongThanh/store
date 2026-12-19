//! Makes the skill visible to every agent on this machine, or in one project, and keeps the companion skills of
//! mattpocock/skills current through Git, or through `npx skills` where that already manages them (ADR 0009).
//! Without `--apply` it only prints the plan.
use crate::{
    agent::{self, AGENTS},
    read_json,
    shell::{self, on_path},
    skill_root, update, Args, Output, Value,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const SKILL: &str = "delivering-tickets";
const COLLECTION: &str = "mattpocock/skills";

fn npx_id(agent: &str) -> &str {
    match agent {
        "claude" => "claude-code",
        "copilot" => "github-copilot",
        agent => agent,
    }
}
/// Codex and Copilot share one folder.
fn skill_dir(agent: &str) -> &'static str {
    if agent == "claude" {
        ".claude/skills"
    } else {
        ".agents/skills"
    }
}
fn show(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\")
        .unwrap_or(&text)
        .replace('\\', "/")
}
fn real(path: &Path) -> Option<PathBuf> {
    path.canonicalize().ok()
}
fn link(link: &Path, target: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("cannot link {}: {e}", show(link));
    fs::create_dir_all(link.parent().unwrap()).map_err(fail)?;
    #[cfg(windows)]
    return junction::create(target, link).map_err(fail);
    #[cfg(not(windows))]
    return std::os::unix::fs::symlink(target, link).map_err(fail);
}
/// Remove a link whose target, inside `owner`, is gone: the collection renames skills.
fn drop_dead_link(link: &Path, owner: &Path) {
    let ours = fs::read_link(link).is_ok_and(|t| Path::new(&show(&t)).starts_with(show(owner)));
    if ours && !link.exists() {
        let _ = if cfg!(windows) {
            fs::remove_dir(link)
        } else {
            fs::remove_file(link)
        };
    }
}

struct Run {
    apply: bool,
    /// Where links go: the home folder, or the project.
    base: PathBuf,
    home: PathBuf,
    project: bool,
    root: PathBuf,
    agents: Vec<&'static str>,
    missing: bool,
    planned: bool,
    /// Created or existing companion links, for the git-ignore note.
    links: Vec<PathBuf>,
}
impl Run {
    fn link(&mut self, from: &Path, target: &Path) -> Result<(), String> {
        self.planned = true;
        if self.apply {
            link(from, target)?;
        }
        println!(
            "{} {} → {}",
            if self.apply { "LINKED" } else { "WOULD LINK" },
            show(from),
            show(target)
        );
        self.links.push(from.into());
        Ok(())
    }
    /// Returns false when the command failed; a failure never falls back to another method.
    fn command(
        &mut self,
        shown: &str,
        run: impl FnOnce() -> Result<bool, String>,
    ) -> Result<bool, String> {
        self.planned = true;
        println!("{} {shown}", if self.apply { "RUN" } else { "WOULD RUN" });
        if self.apply && !run()? {
            println!("FAILED {shown}");
            return Ok(false);
        }
        Ok(true)
    }
    fn git(&mut self, args: &[&str]) -> Result<bool, String> {
        let shown = format!("git {}", args.join(" "));
        self.command(&shown, || {
            Ok(Command::new("git")
                .args(args)
                .status()
                .map_err(|e| format!("git: {e}"))?
                .success())
        })
    }

    fn own_skill(&mut self, check: bool) -> Result<(), String> {
        let target = real(&self.root).ok_or("the skill folder does not exist")?;
        let mut linked = BTreeSet::new();
        for agent in self.agents.clone() {
            let dir = self.base.join(skill_dir(agent));
            let at = dir.join(SKILL);
            // why: Codex and Copilot search .agents/skills deeply, so a skill kept anywhere inside it needs no link.
            let inside = agent != "claude" && real(&dir).is_some_and(|d| target.starts_with(d));
            if inside || real(&at).as_ref() == Some(&target) {
                println!("SKILL OK {agent}")
            } else if at.symlink_metadata().is_ok() {
                self.missing = true;
                println!(
                    "SKILL CONFLICT {agent}: {} exists and is not this skill; move it aside first",
                    show(&at)
                )
            } else {
                self.missing = true;
                println!("SKILL MISSING {agent}");
                if !check && linked.insert(at.clone()) {
                    self.link(&at, &target)?
                }
            }
        }
        Ok(())
    }
    fn find(&self, agent: &str) -> Result<agent::Companions, String> {
        agent::companions(&self.root, &Value::Null, agent, &self.home, &self.base)
    }
    fn clone_dir(&self) -> PathBuf {
        self.base.join(".agents/companions/mattpocock-skills")
    }
    /// Collection skills that `npx skills` installed, by its lock file.
    fn npx_skills(&self) -> Vec<String> {
        let file = if self.project {
            "skills-lock.json"
        } else {
            ".agents/.skill-lock.json"
        };
        let lock = read_json(&self.base.join(file))
            .ok()
            .flatten()
            .unwrap_or(Value::Null);
        let skills = lock["skills"].as_object().into_iter().flatten();
        let mut names: Vec<_> = skills
            .filter(|(_, s)| s["source"] == COLLECTION)
            .map(|(name, _)| name.clone())
            .collect();
        names.sort();
        names
    }
    fn plugin(&self, agent: &str) -> Option<String> {
        if agent == "claude" {
            let installed =
                read_json(&self.home.join(".claude/plugins/installed_plugins.json")).ok()??;
            return installed["plugins"]
                .as_object()?
                .keys()
                .find(|id| id.starts_with("mattpocock-skills@"))
                .cloned();
        }
        let dirs = if agent == "codex" {
            [
                ".codex/plugins/cache/mattpocock",
                ".codex/plugins/mattpocock",
            ]
        } else {
            [
                ".copilot/installed-plugins/mattpocock",
                ".copilot/plugins/mattpocock",
            ]
        };
        dirs.iter()
            .map(|d| self.home.join(d))
            .find(|d| d.exists())
            .map(|d| show(&d))
    }
    /// Skills by name in the clone.
    fn cloned_skills(&self) -> BTreeMap<String, PathBuf> {
        agent::skills_in(&self.clone_dir())
    }

    /// Returns false when a command failed.
    fn companions(&mut self, npx: bool, check: bool) -> Result<bool, String> {
        let clone = self.clone_dir();
        let by_git = clone.join(".git").exists();
        let by_npx = self.npx_skills();
        for agent in self.agents.clone() {
            let dir = self.base.join(skill_dir(agent));
            let copy = by_npx.iter().any(|n| dir.join(n).exists())
                || by_git && self.cloned_skills().keys().any(|n| dir.join(n).exists());
            if let (true, Some(plugin)) = (copy, self.plugin(agent)) {
                println!("DUPLICATE {agent}: the {COLLECTION} plugin ({plugin}) and the copies in {} both load the collection; keep one (the user removes the other)", show(&dir))
            }
        }
        let mut done = true;
        if by_git && !by_npx.is_empty() {
            println!("AMBIGUOUS companions: {} is a git clone and the npx skills lock file lists {}; ask the user which one to manage, then remove the other", show(&clone), by_npx.join(", "))
        } else if npx && by_git {
            return Err(format!("companions are managed by git in {}: remove that folder and its links before switching to npx", show(&clone)));
        } else if !check {
            done = if by_npx.is_empty() && !npx {
                self.by_git(&clone, by_git)?
            } else {
                self.by_npx(&by_npx)?
            };
        }
        for agent in self.agents.clone() {
            let found = self.find(agent)?;
            self.missing |= !found.missing.is_empty() || found.unverified;
            found.lines.iter().for_each(|l| println!("{l} ({agent})"));
        }
        Ok(done)
    }
    fn lacking(&self) -> Result<Vec<(&'static str, Vec<String>)>, String> {
        let mut out = vec![];
        for &agent in &self.agents {
            let found = self.find(agent)?;
            if !found.missing.is_empty() {
                out.push((agent, found.missing))
            }
        }
        Ok(out)
    }
    fn by_npx(&mut self, installed: &[String]) -> Result<bool, String> {
        let scope = if self.project { "" } else { " -g" };
        let mut commands = vec![];
        if !installed.is_empty() {
            commands.push(format!(
                "npx -y skills update{}",
                if self.project { " -p" } else { "" }
            ))
        }
        let agents: Vec<_> = self
            .lacking()?
            .iter()
            .map(|(a, _)| format!("-a {}", npx_id(a)))
            .collect();
        if !agents.is_empty() {
            commands.push(format!(
                "npx -y skills add {COLLECTION}{scope} {} -y",
                agents.join(" ")
            ))
        }
        for command in commands {
            if !self.command(&command, || Ok(shell::inherit(&command)? == 0))? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn by_git(&mut self, clone: &Path, exists: bool) -> Result<bool, String> {
        let at = show(clone);
        if exists {
            if !self.git(&["-C", &at, "pull", "--ff-only", "--quiet"])? {
                return Ok(false);
            }
        } else {
            // A plugin or another copy that already provides every companion is enough: no second copy.
            if self.lacking()?.is_empty() {
                return Ok(true);
            }
            if clone.exists() {
                return Err(format!(
                    "{at} exists and is not a git clone: move it aside first"
                ));
            }
            let url = env::var("DT_COMPANIONS_REPO")
                .unwrap_or_else(|_| format!("https://github.com/{COLLECTION}.git"));
            if !self.git(&["clone", "--quiet", "--depth", "1", &url, &at])? {
                return Ok(false);
            }
        }
        let skills = self.cloned_skills();
        let mut seen = BTreeSet::new();
        for (agent, missing) in self.lacking()? {
            let dir = self.base.join(skill_dir(agent));
            for name in missing {
                let from = dir.join(&name);
                if !seen.insert(from.clone()) {
                    continue;
                }
                drop_dead_link(&from, clone);
                match skills.get(&name) {
                    _ if from.symlink_metadata().is_ok() => println!(
                        "CONFLICT {} exists and is not the skill {name}; move it aside first",
                        show(&from)
                    ),
                    Some(target) => self.link(&from, target)?,
                    None if clone.exists() => println!("NOT IN COLLECTION {name}"),
                    None => {
                        self.planned = true;
                        println!("WOULD LINK {} → {at}", show(&from))
                    }
                }
            }
        }
        Ok(true)
    }
    /// Collection skills neither mapped to a phase nor already reviewed (reference/companion-skills.md).
    fn new_in_collection(&self) -> Result<String, String> {
        let file = self.root.join("reference/companion-skills.md");
        let doc = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", show(&file)))?;
        let reviewed = doc
            .split("## Reviewed, not used")
            .nth(1)
            .unwrap_or("")
            .split("\n## ")
            .next()
            .unwrap_or("");
        let mut known: BTreeSet<_> = reviewed
            .split('`')
            .skip(1)
            .step_by(2)
            .map(String::from)
            .collect();
        known.extend(agent::required(&self.root)?);
        let mut installed: BTreeSet<_> = self.cloned_skills().into_keys().collect();
        installed.extend(self.npx_skills());
        let fresh: Vec<_> = installed.difference(&known).cloned().collect();
        Ok(if fresh.is_empty() {
            "NEW IN COLLECTION none".into()
        } else {
            format!(
                "NEW IN COLLECTION {}: propose a phase for each, add only after the user approves",
                fresh.join(", ")
            )
        })
    }
    fn ignore_note(&self) {
        let own = [".agents/skills", ".claude/skills"].map(|d| self.base.join(d).join(SKILL));
        let all = own
            .into_iter()
            .chain([self.clone_dir()])
            .chain(self.links.iter().cloned());
        let visible: BTreeSet<_> = all
            .filter(|p| p.symlink_metadata().is_ok())
            .filter_map(|p| Some(show(p.strip_prefix(&self.base).ok()?)))
            .filter(|p| {
                let status = Command::new("git")
                    .args(["check-ignore", "-q", p])
                    .current_dir(&self.base)
                    .status();
                status.is_ok_and(|s| s.code() == Some(1))
            })
            .collect();
        if !visible.is_empty() {
            let list: Vec<_> = visible.into_iter().collect();
            println!(
                "NOTE not git-ignored: {}. Add to .gitignore, or commit on purpose",
                list.join(", ")
            )
        }
    }
}

pub fn run(a: &Args) -> Output {
    if a.has("dir") && !a.has("project") {
        return Err("--dir needs --project".into());
    }
    let home = agent::home()?;
    let project = a.has("project");
    let base = if project {
        let dir = if a.has("dir") { a.get("dir") } else { "." };
        real(Path::new(dir))
            .filter(|d| d.is_dir())
            .ok_or_else(|| format!("project folder not found: {dir}"))?
    } else {
        home.clone()
    };
    let base = PathBuf::from(show(&base));
    let agents: Vec<_> = AGENTS.into_iter().filter(|a| on_path(a)).collect();
    println!(
        "AGENTS on this machine: {}",
        if agents.is_empty() {
            "none found on PATH".into()
        } else {
            agents.join(", ")
        }
    );
    println!(
        "SCOPE {}",
        if project {
            format!("project {}", show(&base))
        } else {
            "global".into()
        }
    );
    let (apply, check) = (a.has("apply"), a.has("check"));
    let mut run = Run {
        apply,
        base,
        home,
        project,
        root: skill_root()?,
        agents,
        missing: false,
        planned: false,
        links: vec![],
    };
    if !a.has("companions") {
        run.own_skill(check)?
    }
    let done = run.companions(a.has("npx"), check)?;
    if check {
        return Ok((run.missing.into(), String::new()));
    }
    if !done {
        return Ok((1, String::new()));
    }
    if a.has("companions") {
        println!("{}", run.new_in_collection()?)
    }
    if project {
        run.ignore_note()
    }
    if a.has("since") {
        let changelog = fs::read_to_string(run.root.join("CHANGELOG.md")).unwrap_or_default();
        let changes = update::changes(&changelog, a.get("since"));
        if !changes.is_empty() {
            println!("CHANGES since {}:\n\n{changes}\n", a.get("since"))
        }
    }
    let here = if project {
        run.base.as_path()
    } else {
        Path::new("")
    };
    if let Some(note) = update::pin_note(here) {
        println!("{note}")
    }
    if !apply && run.planned {
        println!("PLAN only: rerun with --apply after the user approves. Restart the agent session afterwards if it loads skills at start.")
    }
    Ok((0, String::new()))
}
