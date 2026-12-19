//! Project commands: quoting, placeholders and running them through the system shell.
use crate::skill_root;
use std::{
    io::{Read, Seek},
    process::Command,
    time::Duration,
};
use wait_timeout::ChildExt;

const LIMIT: u64 = 256 * 1024 * 1024;

/// cmd.exe expands or ends a quoted argument at these characters, and no quoting prevents it.
pub fn check_names<'a>(files: impl IntoIterator<Item = &'a String>) -> Result<(), String> {
    let unsafe_name = |f: &String| f.contains(['"', '%', '!', '\n', '\r']);
    if cfg!(windows) && files.into_iter().any(unsafe_name) {
        return Err("Cannot safely pass this filename to cmd.exe".into());
    }
    Ok(())
}
pub fn quote(files: &[String]) -> String {
    files
        .iter()
        .map(|s| {
            if cfg!(windows) {
                format!("\"{s}\"")
            } else {
                format!("'{}'", s.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
/// This executable, with `/` on every OS.
pub fn own_path() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(exe.display().to_string().replace('\\', "/"))
}
/// Fill `{dt}`, `{skill}` and `{files}`. A pinned project copy of `dt` has no skill folder, so `{skill}` then stays.
/// `{exclude}` is dropped: only the slice check fills it (`gate::with_exclude`).
pub fn fill(command: &str, files: &[String]) -> Result<String, String> {
    let mut command = command.to_string();
    if command.contains("{dt}") {
        command = command.replace("{dt}", &quote(&[own_path()?]));
    }
    if command.contains("{skill}") {
        if let Ok(root) = skill_root() {
            command = command.replace("{skill}", &root.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(command
        .replace("{files}", &quote(files))
        .replace("{exclude}", ""))
}

fn shell(command: &str) -> Command {
    #[cfg(windows)]
    {
        let mut c = Command::new("cmd.exe");
        std::os::windows::process::CommandExt::raw_arg(&mut c, format!("/d /s /c \"{command}\""));
        c
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("sh");
        c.args(["-c", command]);
        c
    }
}
/// Run with the terminal of this process; the exit code, 1 when a signal ended it.
pub fn inherit(command: &str) -> Result<i32, String> {
    let status = shell(command).status().map_err(|e| e.to_string())?;
    Ok(status.code().unwrap_or(1))
}

pub struct Captured {
    pub exit_code: Option<i32>,
    pub ok: bool,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
}
/// Output goes through temporary files, so a verbose command cannot block on a full pipe.
pub fn capture(
    command: &str,
    timeout: Duration,
    env: &[(&str, &str)],
) -> std::io::Result<Captured> {
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut child = shell(command)
        .envs(env.iter().copied())
        .stdin(std::process::Stdio::null())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let status = child.wait_timeout(timeout)?;
    if status.is_none() {
        let _ = child.kill();
        child.wait()?;
    }
    let read = |stream: &mut std::fs::File| -> std::io::Result<String> {
        let mut bytes = vec![];
        stream.rewind()?;
        stream.take(LIMIT).read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    Ok(Captured {
        exit_code: status.and_then(|s| s.code()),
        ok: status.is_some_and(|s| s.success()),
        timed_out: status.is_none(),
        stdout: read(&mut stdout)?,
        stderr: read(&mut stderr)?,
    })
}

/// Whether a program can be started by name.
pub fn on_path(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    let mut names = vec![name.to_string()];
    if cfg!(windows) {
        let extensions = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
        names.extend(extensions.split(';').map(|e| format!("{name}{e}")));
    }
    std::env::split_paths(&path).any(|dir| names.iter().any(|n| dir.join(n).is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_and_unknown_ones_stay() {
        let files = ["a b.js".to_string(), "$&.js".to_string()];
        let q = if cfg!(windows) { '"' } else { '\'' };
        let filled = fill("jest {files} --x {other}", &files).unwrap();
        assert_eq!(
            filled,
            format!("jest {q}a b.js{q} {q}$&.js{q} --x {{other}}")
        );
        assert!(fill("{dt} api", &[])
            .unwrap()
            .ends_with(&format!("{q} api")));
        assert!(!fill("{skill}/x", &[]).unwrap().contains('{'));
    }

    #[test]
    fn a_command_is_captured_with_its_result() {
        let r = capture(
            "echo out&& echo err>&2&& exit 3",
            Duration::from_secs(20),
            &[],
        )
        .unwrap();
        assert_eq!((r.ok, r.timed_out), (false, false));
        assert_eq!((r.stdout.trim(), r.stderr.trim()), ("out", "err"));
        assert!(capture("exit 0", Duration::from_secs(20), &[]).unwrap().ok);
        assert_eq!(inherit("exit 4").unwrap(), 4);
    }

    #[test]
    fn programs_are_found_on_path() {
        assert!(on_path("git"));
        assert!(!on_path("dt-no-such-program"));
    }

    #[cfg(windows)]
    #[test]
    fn names_that_cmd_would_expand_are_refused() {
        assert!(check_names(&["a%PATH%.js".to_string()]).is_err());
        assert!(check_names(&["a b.js".to_string()]).is_ok());
    }
}
