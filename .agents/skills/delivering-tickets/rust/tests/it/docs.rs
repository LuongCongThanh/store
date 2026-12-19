//! The instructions agents follow must name commands and files that exist.
use crate::common::*;
use regex::Regex;
use std::{fs, path::Path, process::Command};

/// Every text file an agent or a person reads, as (path, text). ADRs and the changelog tell history.
fn documents() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let name = posix(path.strip_prefix(skill()).unwrap());
            if path.is_dir() {
                if !matches!(
                    name.as_str(),
                    ".git" | "bin" | "docs" | "rust/target" | "rust/src" | "rust/tests"
                ) {
                    walk(&path, out);
                }
            } else if name != "CHANGELOG.md" {
                out.extend(fs::read_to_string(&path).ok().map(|text| (name, text)));
            }
        }
    }
    let mut out = vec![];
    walk(&skill(), &mut out);
    // Editors may generate ignored hooks beside the workflow files. Check
    // tracked and new deliverables, retaining the filesystem fallback for archives.
    if skill().join(".git").exists() {
        let files = Command::new("git")
            .current_dir(skill())
            .args([
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ])
            .output()
            .unwrap();
        assert!(files.status.success());
        let paths: std::collections::HashSet<_> = files.stdout.split(|b| *b == 0).collect();
        out.retain(|(name, _)| paths.contains(name.as_bytes()));
    }
    out
}
fn help(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_dt"))
        .args(args)
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn one_version() {
    let skill = fs::read_to_string(skill().join("SKILL.md")).unwrap();
    assert!(skill.contains(&format!("\nversion: {}\n", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn documented_commands_and_options_exist() {
    let commands =
        Regex::new(r#"(?:<dt>|\{dt\}|bin[/\\]dt(?:\.exe)?|`dt) ([a-z][a-z0-9-]+)([^`\n]*)"#)
            .unwrap();
    let option = Regex::new(r"(?:^|[\s(\[])--([a-z][a-z-]*)").unwrap();
    let known = help(&["--help"]);
    let mut seen = 0;
    for (file, text) in documents().into_iter().filter(|(f, _)| f.ends_with(".md")) {
        for c in commands.captures_iter(&text) {
            let usage = known
                .lines()
                .find(|l| l.split_whitespace().next() == Some(&c[1]))
                .unwrap_or_else(|| panic!("{file}: no command {:?}", &c[0]));
            // Options after a pipe or `&&` belong to another program.
            let own = c[2].split(['|', '&', ';']).next().unwrap();
            for o in option.captures_iter(own) {
                assert!(
                    usage.contains(&format!("--{}", &o[1])),
                    "{file}: {:?} has no --{}",
                    &c[0],
                    &o[1]
                );
            }
            seen += 1;
        }
    }
    assert!(seen > 50, "the pattern found only {seen} commands");
}

#[test]
fn no_javascript_is_left() {
    // The config check and HOOKS.md name the old scripts to say what replaces them.
    let allowed = ["hook-templates/HOOKS.md", "README.md"];
    for (file, text) in documents() {
        let script = [".mjs", ".cjs", ".js", "package.json"]
            .iter()
            .any(|end| file.ends_with(end));
        assert!(!script, "{file}");
        assert!(
            allowed.contains(&file.as_str()) || !text.contains(".mjs"),
            "{file} names a .mjs script"
        );
    }
}

// Match the ATX headings used here, preserving Vietnamese accents.
fn heading_ids(text: &str) -> Vec<String> {
    let mut fence: Option<&str> = None;
    let mut ids = Vec::new();
    for line in text.lines().map(str::trim_start) {
        if let Some(marker) = fence {
            if line.starts_with(marker) {
                fence = None;
            }
            continue;
        }
        if let Some(marker) = ["```", "~~~"].into_iter().find(|m| line.starts_with(m)) {
            fence = Some(marker);
            continue;
        }
        let Some((prefix, title)) = line.split_once(' ') else {
            continue;
        };
        if (1..=6).contains(&prefix.len()) && prefix.chars().all(|c| c == '#') {
            let id: String = title
                .trim()
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
                .collect();
            ids.push(id.replace(' ', "-"));
        }
    }
    ids
}

#[test]
fn heading_links_ignore_code_samples_and_keep_accents() {
    assert_eq!(
        heading_ids("```bash\n# Example\n```\n## Kiểm tra `dt`\n"),
        ["kiểm-tra-dt"]
    );
}

#[test]
fn links_between_documents_resolve() {
    let link = Regex::new(r"\]\(([^)#:]*)(?:#([^)]+))?\)").unwrap();
    for (file, text) in documents() {
        if !file.ends_with(".md") || file.starts_with("templates/") {
            continue;
        }
        let source = skill().join(&file);
        for c in link.captures_iter(&text) {
            let target = if c[1].is_empty() {
                source.clone()
            } else {
                source.parent().unwrap().join(&c[1])
            };
            assert!(target.exists(), "{file}: {}", &c[1]);
            if let Some(anchor) = c.get(2) {
                let body = fs::read_to_string(&target).unwrap();
                assert!(
                    heading_ids(&body).iter().any(|id| id == anchor.as_str()),
                    "{file}: missing heading in {}",
                    &c[0]
                );
            }
        }
    }
}
