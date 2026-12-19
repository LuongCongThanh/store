//! The dt version a project pins for its hooks (`dt.lock`) and the per-machine cache its launcher `dt.sh` runs from.
use crate::skill_root;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

pub const LAUNCHER: &str = include_str!("../../hook-templates/dt.sh");
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `<os>-<cpu>` as `dt.sh` and the release files name it.
pub fn target() -> String {
    let arm = cfg!(windows) && env::var("PROCESSOR_IDENTIFIER").is_ok_and(|v| v.starts_with("ARM"));
    let cpu = if arm || env::consts::ARCH == "aarch64" {
        "arm64"
    } else {
        "x64"
    };
    format!("{}-{cpu}", env::consts::OS)
}
fn sha256(file: &Path) -> Result<String, String> {
    let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
fn own_binary() -> Result<PathBuf, String> {
    env::current_exe().map_err(|e| e.to_string())
}

#[derive(Clone, PartialEq, Debug)]
pub struct Pin {
    pub version: String,
    pub repo: String,
    /// Checksum by target.
    pub sums: BTreeMap<String, String>,
}
impl Pin {
    pub fn parse(text: &str) -> Self {
        let mut pin = Self {
            version: String::new(),
            repo: String::new(),
            sums: BTreeMap::new(),
        };
        for line in text.lines() {
            match line.split_whitespace().collect::<Vec<_>>()[..] {
                ["version", v] => pin.version = v.into(),
                ["repo", r] => pin.repo = r.into(),
                ["sha256", target, sum] => drop(pin.sums.insert(target.into(), sum.into())),
                _ => {}
            }
        }
        pin
    }
    pub fn render(&self) -> String {
        let mut text = format!("version {}\nrepo {}\n", self.version, self.repo);
        for (target, sum) in &self.sums {
            text += &format!("sha256 {target} {sum}\n")
        }
        text
    }
    /// This build: every target of its release when the release checksums came with it, else this machine's only.
    pub fn own() -> Result<Self, String> {
        let own = sha256(&own_binary()?)?;
        let listed = skill_root()
            .and_then(|root| {
                fs::read_to_string(root.join("bin/SHA256SUMS")).map_err(|e| e.to_string())
            })
            .unwrap_or_default();
        let mut sums = release_sums(&listed);
        if !sums.values().any(|sum| *sum == own) {
            sums = [(target(), own)].into();
        }
        Ok(Self {
            version: VERSION.into(),
            repo: env!("CARGO_PKG_REPOSITORY").into(),
            sums,
        })
    }
    /// The pin after an upgrade to `new`: the same version keeps the targets that other machines added.
    pub fn upgraded(&self, new: &Self) -> Self {
        let mut pin = new.clone();
        if self.version == new.version {
            for (target, sum) in &self.sums {
                pin.sums
                    .entry(target.clone())
                    .or_insert_with(|| sum.clone());
            }
        }
        pin
    }
    fn cached(&self) -> Result<PathBuf, String> {
        let sum = self
            .sums
            .get(&target())
            .ok_or_else(|| format!("dt.lock pins no checksum for {}", target()))?;
        let var = |name: &str| {
            env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let base = match var("DT_CACHE_DIR") {
            Some(dir) => dir,
            None => var("HOME")
                .or_else(env::home_dir)
                .ok_or("Missing home directory")?
                .join(".cache/delivering-tickets"),
        };
        Ok(base
            .join(sum)
            .join(format!("dt{}", env::consts::EXE_SUFFIX)))
    }
    /// Why the hooks cannot run on this machine, if so.
    pub fn runtime_problem(&self) -> Option<String> {
        let file = match self.cached() {
            Ok(file) => file,
            Err(e) => return Some(e),
        };
        let sound = file.is_file() && sha256(&file).ok().as_ref() == self.sums.get(&target());
        (!sound).then(|| format!("dt {} is not set up on this machine", self.version))
    }
    /// Put this binary into the cache when it is the pinned one, so that this machine needs no download.
    pub fn seed(&self) -> Result<(), String> {
        let own = own_binary()?;
        if self.runtime_problem().is_none() || self.sums.get(&target()) != Some(&sha256(&own)?) {
            return Ok(());
        }
        let file = self.cached()?;
        let dir = file.parent().unwrap();
        fs::create_dir_all(dir)
            .and_then(|()| tempfile::NamedTempFile::new_in(dir))
            .and_then(|tmp| {
                let tmp = tmp.into_temp_path();
                fs::copy(&own, &tmp)?;
                tmp.persist(&file).map_err(|e| e.error)
            })
            .map_err(|e| format!("{}: {e}", file.display()))
    }
}
/// `<checksum>  dt-<target>[.exe]` lines, as sha256sum prints them.
fn release_sums(text: &str) -> BTreeMap<String, String> {
    let entry = |line: &str| {
        let (sum, name) = line.split_once(char::is_whitespace)?;
        let name = name.trim_start().trim_start_matches('*').trim_end();
        let target = name.strip_prefix("dt-")?;
        Some((
            target.strip_suffix(".exe").unwrap_or(target).into(),
            sum.into(),
        ))
    };
    text.lines().filter_map(entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(version: &str, sums: &[(&str, &str)]) -> Pin {
        let sums = sums
            .iter()
            .map(|(t, s)| (t.to_string(), s.to_string()))
            .collect();
        Pin {
            version: version.into(),
            repo: "https://example.com/r".into(),
            sums,
        }
    }

    #[test]
    fn a_pin_survives_a_round_trip_and_crlf() {
        let p = pin("1.2.3", &[("linux-x64", "aa"), ("windows-arm64", "bb")]);
        assert_eq!(Pin::parse(&p.render()), p);
        assert_eq!(Pin::parse(&p.render().replace('\n', "\r\n")), p);
    }

    #[test]
    fn an_upgrade_keeps_other_targets_only_within_a_version() {
        let old = pin("1.0.0", &[("linux-x64", "a"), ("macos-arm64", "m")]);
        let same = old.upgraded(&pin("1.0.0", &[("linux-x64", "b")]));
        assert_eq!(
            same,
            pin("1.0.0", &[("linux-x64", "b"), ("macos-arm64", "m")])
        );
        assert_eq!(
            old.upgraded(&pin("1.1.0", &[("linux-x64", "b")])),
            pin("1.1.0", &[("linux-x64", "b")])
        );
    }

    #[test]
    fn release_checksums_name_their_target() {
        let sums = release_sums("aa  dt-linux-x64\nbb *dt-windows-arm64.exe\r\ncc  notes.txt\n\n");
        assert_eq!(
            sums,
            pin("", &[("linux-x64", "aa"), ("windows-arm64", "bb")]).sums
        );
    }
}
