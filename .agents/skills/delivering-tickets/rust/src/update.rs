//! Moves an installed skill to the latest release (ADR 0010). The install script of that release does the work, so a
//! mistake in an old version never blocks the way to a new one; this module finds the release and the script.
use crate::{agent, config, pin::Pin, read_json, shell, Args, Output, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const REPO: &str = env!("CARGO_PKG_REPOSITORY");
const SCRIPT: &str = if cfg!(windows) {
    "install.ps1"
} else {
    "install.sh"
};

/// `1.2.3`, with or without `v`, as numbers to compare.
fn version(text: &str) -> Option<[u64; 3]> {
    let mut parts = text.trim().trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse().ok();
    Some([next()?, next()?, next()?])
}
fn setting(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}
/// The output of a program that succeeded.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let run = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&run.stdout).trim().to_string();
    (run.status.success() && !text.is_empty()).then_some(text)
}
/// The tag of the latest published release, found the way the install scripts find it.
fn latest() -> Result<String, String> {
    let repo = setting("DT_REPO").unwrap_or_else(|| REPO.into());
    let site = repo.trim_end_matches(".git");
    let tag = if let Some(mirror) = setting("DT_RELEASE_BASE") {
        output("curl", &["-fsSL", &format!("{mirror}/latest")])
    } else {
        let page = format!("{site}/releases/latest");
        output("curl", &["-fsSLI", "-w", "\n%{url_effective}", &page])
            .and_then(|text| Some(text.rsplit_once("/releases/tag/")?.1.to_string()))
            .or_else(|| {
                let view = ["release", "view", "--repo", site];
                output(
                    "gh",
                    &[&view[..], &["--json", "tagName", "--jq", ".tagName"]].concat(),
                )
            })
    };
    tag.filter(|tag| version(tag).is_some()).ok_or_else(|| {
        format!("cannot find the latest release of {site}: check the connection and your access to the repo")
    })
}
fn git(skill: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let run = Command::new("git")
        .arg("-C")
        .arg(skill)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if run.status.success() {
        return Ok(run.stdout);
    }
    Err(format!(
        "git {}: {}",
        args[0],
        String::from_utf8_lossy(&run.stderr).trim()
    ))
}
/// The install script of a branch or tag, in a temporary file.
fn script(skill: &Path, name: &str) -> Result<tempfile::TempPath, String> {
    // Nothing but FETCH_HEAD changes here: the script itself checks the copy before it touches it.
    let shallow = git(skill, &["rev-parse", "--is-shallow-repository"])?.starts_with(b"true");
    let mut fetch = vec!["fetch", "--quiet", "--no-tags"];
    if shallow {
        fetch.push("--depth=1");
    }
    git(skill, &[&fetch[..], &["origin", name]].concat())?;
    let text = git(skill, &["show", &format!("FETCH_HEAD:{SCRIPT}")])?;
    let suffix = format!(".{}", SCRIPT.rsplit('.').next().unwrap());
    let file = tempfile::Builder::new()
        .suffix(&suffix)
        .tempfile()
        .map_err(|e| e.to_string())?
        .into_temp_path();
    fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(file)
}
fn installed(project: Option<&str>) -> Result<PathBuf, String> {
    let base = match project {
        Some(dir) => Path::new(dir)
            .is_dir()
            .then(|| PathBuf::from(dir))
            .ok_or_else(|| format!("project folder not found: {dir}"))?,
        None => agent::home()?,
    };
    let skill = base.join(".agents/skills/delivering-tickets");
    if skill.join(".git").exists() {
        return Ok(skill);
    }
    let at = skill.display().to_string().replace('\\', "/");
    Err(if skill.exists() {
        format!("{at} is not a git clone of the skill: move it aside and run the install script")
    } else if project.is_some() {
        format!("no skill installed at {at}")
    } else {
        format!("no skill installed at {at}; for one installed in a project, add --project [--dir <root>]")
    })
}

pub fn run(a: &Args) -> Output {
    if a.has("dir") && !a.has("project") {
        return Err("--dir needs --project".into());
    }
    let project = a
        .has("project")
        .then(|| if a.has("dir") { a.get("dir") } else { "." });
    let skill = installed(project)?;
    let text = fs::read_to_string(skill.join("SKILL.md")).map_err(|e| format!("SKILL.md: {e}"))?;
    let own = agent::frontmatter(&text, "version").ok_or("SKILL.md has no version")?;
    if a.has("check") {
        let tag = latest()?;
        let new = tag.trim_start_matches('v');
        return Ok(if version(new) > version(own) {
            (1, format!("UPDATE AVAILABLE {own} -> {new}"))
        } else {
            (0, format!("UP TO DATE {own}: the latest release is {new}"))
        });
    }
    let name = match setting("DT_REF") {
        Some(name) => name,
        None => latest()?,
    };
    let script = script(&skill, &name)?;
    let mut command = if cfg!(windows) {
        let mut c = Command::new("powershell");
        // Started under PowerShell 7, Windows PowerShell would inherit module folders it cannot load from.
        c.env_remove("PSModulePath");
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script);
        c.args(project.map(|_| "-Project"));
        c
    } else {
        let mut c = Command::new("bash");
        c.arg(&script).args(project.map(|_| "--project"));
        c
    };
    if let Some(dir) = project {
        let dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
        command
            .arg(if cfg!(windows) { "-Dir" } else { "--dir" })
            .arg(dir);
    }
    let status = command
        .status()
        .map_err(|e| format!("cannot run {SCRIPT}: {e}"))?;
    Ok((!status.success() as u8, String::new()))
}

/// The changelog of every version after `since`, up to this one.
pub fn changes(changelog: &str, since: &str) -> String {
    let own = version(env!("CARGO_PKG_VERSION"));
    let mut wanted = false;
    let mut lines = vec![];
    for line in changelog.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            let this = version(heading.split_whitespace().next().unwrap_or(""));
            wanted = this.is_some() && this > version(since) && this <= own;
        }
        if wanted {
            lines.push(line)
        }
    }
    lines.join("\n").trim_end().to_string()
}
/// What to do when the hooks of the project in `base` still run another version (ADR 0008).
pub fn pin_note(base: &Path) -> Option<String> {
    let cfg = read_json(&base.join("delivery.config.json"))
        .ok()
        .flatten()
        .unwrap_or(Value::Null);
    let lock = base
        .join(config::string(&cfg, "/paths/hooks"))
        .join("dt.lock");
    let pinned = Pin::parse(&fs::read_to_string(lock).ok()?).version;
    let own = env!("CARGO_PKG_VERSION");
    (version(&pinned) < version(own)).then(|| {
        let dt = shell::own_path().unwrap_or_else(|_| "dt".into());
        format!("HOOKS of this project run dt {pinned}. To move them to {own}, run in the project: \"{dt}\" install-hooks --upgrade --write, then commit dt.lock")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(version("v0.10.0") > version("0.9.9"));
        assert_eq!(version("v1.2.3"), version("1.2.3\n"));
        assert_eq!(version("main"), None);
        assert_eq!(version("1.2"), None);
    }

    #[test]
    fn only_the_changes_since_the_old_version_are_shown() {
        let own = env!("CARGO_PKG_VERSION");
        let text = format!("# Changelog\n\n## Unreleased\n\n- later\n\n## {own} (2026-12-16)\n\n- new\n\n## 0.0.2\n\n- middle\n\n## 0.0.1\n\n- old\n");
        let all = changes(&text, "0.0.1");
        assert_eq!(
            all,
            format!("## {own} (2026-12-16)\n\n- new\n\n## 0.0.2\n\n- middle")
        );
        assert_eq!(changes(&text, own), "");
    }
}
