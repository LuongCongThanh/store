//! Onboarding helper (reference/onboarding.md), run from the project root. It only reads, except `--write-blocks`, which
//! rewrites the text between the block markers and nothing else.
use crate::{
    agent::AGENTS,
    config, install_hooks, read_json,
    scope::git,
    shell::{self, on_path},
    state::{items, word},
    Args, Output, Value, COMMANDS,
};
use regex::Regex;
use serde_json::{json, Map};
use std::{fs, path::Path};

const BLOCK_START: &str = "<!-- delivering-tickets:start -->";
const BLOCK_END: &str = "<!-- delivering-tickets:end -->";
const BLOCK: &str = include_str!("../../templates/agent-block.md");

fn agent_file(agent: &str) -> Option<(&'static str, &'static str)> {
    Some(match agent {
        "claude" => ("CLAUDE.md", "`/delivering-tickets <KEY>`"),
        "codex" => ("AGENTS.md", "`$delivering-tickets <KEY>`"),
        "copilot" => (
            ".github/copilot-instructions.md",
            "\"Use the /delivering-tickets skill for <KEY>\"",
        ),
        _ => return None,
    })
}

/// reference/onboarding-checklist.md as data: where to look; the agent classifies what is found.
const CHECKLIST: &[(&str, &str, &[&str])] = &[
    (
        "instructions",
        "Claude Code instructions",
        &["CLAUDE.md", "CLAUDE.local.md", ".claude/rules/*.md"],
    ),
    (
        "instructions",
        "Codex / generic instructions",
        &["AGENTS.md"],
    ),
    (
        "instructions",
        "Copilot instructions",
        &[
            ".github/copilot-instructions.md",
            ".github/instructions/*.instructions.md",
        ],
    ),
    (
        "instructions",
        "Agent settings and hooks",
        &[
            ".claude/settings.json",
            ".claude/hooks/",
            ".codex/hooks.json",
            ".codex/config.toml",
            ".github/hooks/",
        ],
    ),
    (
        "instructions",
        "Installed project skills",
        &[".claude/skills/", ".agents/skills/", ".github/skills/"],
    ),
    (
        "domain",
        "Glossary",
        &[
            "GLOSSARY.md",
            "GLOSSARY-MAP.md",
            "CONTEXT.md",
            "docs/glossary*",
        ],
    ),
    ("domain", "ADRs", &["docs/adr/", "docs/decisions/", "adr/"]),
    (
        "standards",
        "Coding standards",
        &[
            "CONTRIBUTING.md",
            "docs/*convention*",
            "docs/*standard*",
            ".editorconfig",
        ],
    ),
    (
        "standards",
        "Naming / structure",
        &["docs/*naming*", "docs/*structure*"],
    ),
    (
        "standards",
        "Test docs",
        &["docs/testing/", "docs/*test*", "TESTING.md"],
    ),
    (
        "standards",
        "E2E conventions",
        &["e2e/CONVENTIONS.md", "e2e/README.md", "cypress/README.md"],
    ),
    (
        "standards",
        "Test runner",
        &[
            "jest.config.*",
            "vitest.config.*",
            "pytest.ini",
            "pyproject.toml",
            "go.mod",
        ],
    ),
    (
        "standards",
        "E2E runner",
        &["playwright.config.*", "cypress.config.*"],
    ),
    (
        "standards",
        "Lint / format",
        &[
            "eslint.config.*",
            ".eslintrc*",
            "biome.json",
            "ruff.toml",
            ".prettierrc*",
        ],
    ),
    (
        "standards",
        "Typecheck",
        &["tsconfig*.json", "mypy.ini", "pyrightconfig.json"],
    ),
    (
        "commands",
        "Project scripts",
        &[
            "package.json",
            "scripts/",
            "Makefile",
            "justfile",
            "Taskfile.yml",
        ],
    ),
    (
        "commands",
        "CI",
        &[
            ".github/workflows/",
            ".gitlab-ci.yml",
            "azure-pipelines.yml",
        ],
    ),
    (
        "git",
        "Hook manager",
        &[
            ".husky/",
            "lefthook.yml",
            ".lefthook.yml",
            ".pre-commit-config.yaml",
        ],
    ),
    (
        "git",
        "Commit rules",
        &["commitlint.config.*", ".commitlintrc*"],
    ),
    (
        "git",
        "PR template",
        &[
            ".github/PULL_REQUEST_TEMPLATE.md",
            ".github/pull_request_template.md",
            "docs/pull_request_template.md",
        ],
    ),
    ("sources", "MCP servers", &[".mcp.json"]),
    (
        "sources",
        "API contract",
        &["openapi.*", "swagger.*", "docs/openapi.*", "api/openapi.*"],
    ),
    ("sources", "Env files (names only)", &[".env", ".env.*"]),
    (
        "folders",
        "Ticket docs",
        &["docs/tickets/", "docs/reports/", "docs/specs/"],
    ),
    ("folders", "Evidence", &["evidence/"]),
    (
        "folders",
        "Retro",
        &["docs/retro*", "docs/retrospectives/", "retro/"],
    ),
    (
        "folders",
        "Gotchas",
        &["docs/gotchas/", "docs/delivery/gotchas/"],
    ),
];
/// Capability, dependency pattern, paths.
const SIGNALS: &[(&str, &str, &[&str])] = &[
    (
        "i18n",
        r"^(next-intl|i18next|react-i18next|vue-i18n|react-intl|@lingui/)",
        &[
            "locales/",
            "lang/",
            "src/locales/",
            "src/lang/",
            "public/locales/",
            "src/i18n/",
            "messages/",
        ],
    ),
    (
        "boundaries",
        r"^(dependency-cruiser|eslint-plugin-boundaries|@nx/enforce-module-boundaries)$",
        &[
            ".dependency-cruiser.js",
            ".dependency-cruiser.cjs",
            "nx.json",
        ],
    ),
    (
        "scoped-typecheck",
        r"^(typescript|mypy|pyright)$",
        &["tsconfig.json", "mypy.ini", "pyrightconfig.json", "go.mod"],
    ),
    (
        "related-tests",
        r"^(jest|vitest)$",
        &["jest.config.*", "vitest.config.*", "pytest.ini"],
    ),
    (
        "api-contract",
        r"^$",
        &["openapi.*", "swagger.*", "docs/openapi.*", "api/openapi.*"],
    ),
    (
        "design-assets",
        r"^(iconsax-react|lucide-react|@tabler/icons|react-icons|@heroicons/)",
        &["src/assets/icons/", "public/icons/"],
    ),
    (
        "e2e",
        r"^(@playwright/test|playwright|cypress)$",
        &["playwright.config.*", "cypress.config.*"],
    ),
    (
        "a11y",
        r"^@axe-core/|^(axe-core|jest-axe|cypress-axe)$",
        &[],
    ),
    ("visual", r"^(chromatic|@percy/)|^storybook$", &[]),
];
/// Lock file, package manager, how it runs a script.
const LOCKFILES: [(&str, &str, &str); 7] = [
    ("pnpm-lock.yaml", "pnpm", "pnpm"),
    ("yarn.lock", "yarn", "yarn"),
    ("bun.lockb", "bun", "bun run"),
    ("bun.lock", "bun", "bun run"),
    ("package-lock.json", "npm", "npm run"),
    ("poetry.lock", "poetry", "poetry run"),
    ("uv.lock", "uv", "uv run"),
];
const STEPS: [(&str, &str); 7] = [
    ("lint", "^lint$"),
    ("format", "^(format|prettier|fmt)$"),
    ("typecheck", "^(typecheck|type-check|tsc|types)$"),
    ("test", "^test$"),
    ("e2e", "^(test:)?e2e$"),
    ("dev", "^(dev|start)$"),
    ("install", "^install$"),
];
fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid pattern")
}
/// Scanning goes on when one project file is broken.
fn json_file(file: &str) -> Value {
    read_json(Path::new(file))
        .ok()
        .flatten()
        .unwrap_or(Value::Null)
}
fn keys(v: &Value) -> impl Iterator<Item = &String> {
    v.as_object().into_iter().flat_map(Map::keys)
}

/// A pattern is a path, a folder ("dir/") or a path whose last segment has "*".
fn find_paths(root: &Path, patterns: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = vec![];
    let mut add = |f: String| {
        if !found.contains(&f) {
            found.push(f)
        }
    };
    for pattern in patterns {
        let (dir, base) = pattern
            .trim_end_matches('/')
            .rsplit_once('/')
            .unwrap_or(("", pattern.trim_end_matches('/')));
        if !base.contains('*') {
            let path = root.join(pattern);
            if path.exists() && (!pattern.ends_with('/') || path.is_dir()) {
                add(pattern.to_string())
            }
            continue;
        }
        // why: docs names vary in case (docs/11-NAMING_CONVENTIONS.md); a wildcard is a search, so it ignores case.
        let name = re(&format!(
            "(?i)^{}$",
            regex::escape(base).replace(r"\*", ".*")
        ));
        let mut entries: Vec<_> = fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let file = entry.file_name().to_string_lossy().into_owned();
            if name.is_match(&file) {
                let slash = if entry.path().is_dir() { "/" } else { "" };
                let dir = if dir.is_empty() {
                    String::new()
                } else {
                    format!("{dir}/")
                };
                add(format!("{dir}{file}{slash}"))
            }
        }
    }
    found
}
fn here(patterns: &[&str]) -> Vec<String> {
    find_paths(Path::new("."), patterns)
}

struct Package {
    manager: Value,
    scripts: Value,
    steps: Map<String, Value>,
    reference_only: Vec<String>,
    deps: Vec<String>,
}
fn package() -> Package {
    let package = json_file("package.json");
    let lock = LOCKFILES.iter().find(|(file, ..)| Path::new(file).exists());
    let (manager, run) = match lock {
        Some((file, name, run)) => (json!({"name": name, "run": run, "lockfile": file}), *run),
        None if !package.is_null() => (
            json!({"name": "npm", "run": "npm run", "lockfile": null}),
            "npm run",
        ),
        None => (Value::Null, "npm run"),
    };
    let scripts = if package["scripts"].is_object() {
        package["scripts"].clone()
    } else {
        json!({})
    };
    let destructive = re("(?i)(seed|deploy|release|publish|db:|migrat|reset|drop|destroy|prune)");
    let mut steps = Map::new();
    for name in keys(&scripts) {
        if let Some((step, _)) = STEPS.iter().find(|(_, p)| re(p).is_match(name)) {
            steps
                .entry(*step)
                .or_insert_with(|| format!("{run} {name}").into());
        }
    }
    let deps = ["dependencies", "devDependencies", "peerDependencies"];
    Package {
        manager,
        reference_only: keys(&scripts)
            .filter(|n| destructive.is_match(n))
            .cloned()
            .collect(),
        deps: deps
            .iter()
            .flat_map(|d| keys(&package[*d]))
            .cloned()
            .collect(),
        scripts,
        steps,
    }
}
/// The test runner of the project in the current folder and the `commands.testExclude` that leaves out the tests
/// the user accepted red. Its placeholders: `gate::exclude`.
pub fn exclude_option() -> Option<(&'static str, &'static str)> {
    let deps = package().deps;
    let has = |name: &str| deps.iter().any(|d| d == name);
    let pyproject = fs::read_to_string("pyproject.toml").unwrap_or_default();
    if has("vitest") || !here(&["vitest.config.*"]).is_empty() {
        Some(("vitest", r#"-t "^(?!.*({pattern}))""#))
    } else if has("jest") || !here(&["jest.config.*"]).is_empty() {
        Some(("jest", r#"-t "^(?!.*({pattern}))""#))
    } else if !here(&["pytest.ini", "conftest.py"]).is_empty() || pyproject.contains("[tool.pytest")
    {
        Some(("pytest", r#"-k "not ({patternOr})""#))
    } else if Path::new("go.mod").exists() {
        Some(("go", r#"-skip "{patternGo}""#))
    } else {
        None
    }
}
fn capabilities(deps: &[String]) -> Map<String, Value> {
    let mut out = Map::new();
    let mut add = |name: &str, signals: Vec<String>| {
        if !signals.is_empty() {
            out.insert(name.into(), signals.into());
        }
    };
    for (name, pattern, paths) in SIGNALS {
        let pattern = re(pattern);
        let mut signals: Vec<_> = deps
            .iter()
            .filter(|d| pattern.is_match(d))
            .map(|d| format!("dependency {d}"))
            .collect();
        signals.extend(here(paths));
        add(name, signals);
    }
    // Names only: a value may be a secret.
    let url = re(r"(?m)^\s*(?:export\s+)?([A-Z0-9_]*(?:API|BACKEND|BASE)_?URL[A-Z0-9_]*)\s*=");
    let names = |file: String| {
        let text = fs::read_to_string(&file).unwrap_or_default();
        url.captures_iter(&text)
            .map(|c| format!("{file}: {}", &c[1]))
            .collect::<Vec<_>>()
    };
    add(
        "real-api",
        here(&[".env", ".env.*"])
            .into_iter()
            .flat_map(names)
            .collect(),
    );
    let mcp = json_file(".mcp.json");
    let servers = if mcp["mcpServers"].is_null() {
        &mcp["servers"]
    } else {
        &mcp["mcpServers"]
    };
    let docs = re("(?i)confluence|atlassian|notion|google|gdrive|docs");
    add(
        "doc-source",
        keys(servers)
            .filter(|n| docs.is_match(n))
            .map(|n| format!("mcp server {n}"))
            .collect(),
    );
    out
}
fn git_info() -> Value {
    let lines = |args: &[&str]| -> Vec<String> {
        git(args)
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect()
    };
    let subjects = lines(&["log", "-30", "--format=%s"]);
    let key = re(r"\b([A-Z][A-Z0-9]+)-\d+\b");
    let mut counts: Vec<(String, usize)> = vec![];
    for found in subjects.iter().filter_map(|s| key.captures(s)) {
        match counts.iter_mut().find(|(prefix, _)| *prefix == found[1]) {
            Some((_, n)) => *n += 1,
            None => counts.push((found[1].into(), 1)),
        }
    }
    counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let prefixes: Vec<_> = counts.into_iter().map(|(p, _)| p).collect();
    let head = lines(&["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]);
    let head = head
        .first()
        .map(|h| h.trim_start_matches("origin/").to_string());
    let branches = lines(&["branch", "-a", "--format=%(refname:short)"]);
    json!({
        "defaultBranch": head.or_else(|| lines(&["branch", "--show-current"]).into_iter().next()),
        "keyPatternGuess": (!prefixes.is_empty()).then(|| format!(r"(?:{})-\d+", prefixes.join("|"))),
        "recentSubjects": subjects[..subjects.len().min(10)],
        "branches": branches[..branches.len().min(30)],
    })
}
/// .gitignore lines that would hide what ADR 0005 commits.
fn ignored_paths(cfg: &Value) -> Vec<String> {
    let watched = ["state", "evidence", "tickets"]
        .map(|p| config::string(cfg, &format!("/paths/{p}")).trim_end_matches('/'));
    let tail = re(r"/(\*\*?)?$");
    let hides = |line: &&str| {
        !line.starts_with(['#', '!'])
            && watched.contains(&&*tail.replace(line.strip_prefix('/').unwrap_or(line), ""))
    };
    let text = fs::read_to_string(".gitignore").unwrap_or_default();
    text.lines()
        .map(str::trim)
        .filter(hides)
        .map(String::from)
        .collect()
}
fn hooks() -> Value {
    let manager = install_hooks::manager();
    let mut found = vec![];
    if !manager.manual {
        let names = fs::read_dir(&manager.at)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned());
        found = names
            .filter(|n| !n.ends_with(".sample") && !n.starts_with('.') && n != "_")
            .map(|n| format!("{}/{n}", manager.at))
            .collect();
        found.sort();
    }
    let at = if manager.manual { "file" } else { "dir" };
    json!({
        "manager": {"name": manager.name, at: manager.at},
        "gitHooks": found,
        "claudeHooks": install_hooks::claude_hooks(),
        "codexHooks": Path::new(".codex/hooks.json").exists(),
    })
}

fn audit() -> Value {
    let test = Regex::new(r"\b(npm|pnpm|yarn|bun)\s+(?:run\s+)?test\b").unwrap();
    let mut managers = std::collections::BTreeMap::<String, Vec<String>>::new();
    for agent in AGENTS {
        let path = agent_file(agent).unwrap().0;
        if let Ok(body) = fs::read_to_string(path) {
            for (i, line) in body.lines().enumerate() {
                for found in test.captures_iter(line) {
                    managers
                        .entry(found[1].to_owned())
                        .or_default()
                        .push(format!("{path}:{}", i + 1));
                }
            }
        }
    }
    let mut findings = vec![];
    if managers.len() > 1 {
        findings.push(json!({"kind":"TEST_MANAGER_CONFLICT","references":managers}));
    }
    let locks = here(&[
        "yarn.lock",
        "package-lock.json",
        "pnpm-lock.yaml",
        "bun.lock",
        "bun.lockb",
    ]);
    if locks.len() > 1 {
        findings.push(json!({"kind":"MULTIPLE_LOCKFILES","references":locks}));
    }
    let skills: Vec<_> = here(&[".github/skills/*", ".agents/skills/*", ".claude/skills/*"])
        .into_iter()
        .map(|path| format!("{path}/SKILL.md"))
        .filter(|path| Path::new(path).is_file())
        .collect();
    json!({"findings":findings,"projectSkills":skills})
}

fn scan(cfg: Option<Value>) -> Output {
    let exists = cfg.is_some();
    let cfg = cfg.unwrap_or(Value::Null);
    let package = package();
    let checklist = CHECKLIST
        .iter()
        .map(|(area, item, patterns)| json!({"area": area, "item": item, "found": here(patterns)}));
    let blocks = AGENTS.map(|a| {
        (
            a.to_string(),
            Value::from(block_status(agent_file(a).unwrap().0)),
        )
    });
    let scan = json!({
        "skillVersion": env!("CARGO_PKG_VERSION"),
        "configExists": exists,
        "audit":audit(),
        "agentsOnMachine": AGENTS.iter().filter(|a| on_path(a)).collect::<Vec<_>>(),
        "checklist": checklist.collect::<Vec<_>>(),
        "packageManager": package.manager,
        "commandGuesses": package.steps,
        "scripts": package.scripts,
        "referenceOnly": package.reference_only,
        "capabilities": capabilities(&package.deps),
        "testExclude": exclude_option().map(|(runner, option)| json!({"runner": runner, "option": option})),
        "git": git_info(),
        "hooks": hooks(),
        "ignoredDeliveryPaths": ignored_paths(&cfg),
        "instructionBlocks": Map::from_iter(blocks),
    });
    eprintln!("{}", summary(&scan).join("\n"));
    Ok((
        0,
        serde_json::to_string_pretty(&scan).map_err(|e| e.to_string())?,
    ))
}
fn join(v: &Value, separator: &str) -> String {
    items(v)
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(separator)
}
fn or<'a>(text: &'a str, other: &'a str) -> &'a str {
    if text.is_empty() {
        other
    } else {
        text
    }
}
fn summary(scan: &Value) -> Vec<String> {
    let config = if scan["configExists"] == true {
        "exists (re-onboarding: show differences only)"
    } else {
        "missing"
    };
    let mut lines = vec![
        format!(
            "SCAN delivering-tickets {}; config {config}",
            word(&scan["skillVersion"])
        ),
        format!(
            "AGENTS on this machine: {}",
            or(&join(&scan["agentsOnMachine"], ", "), "none on PATH")
        ),
    ];
    for issue in items(&scan["audit"]["findings"]) {
        lines.push(format!(
            "AUDIT {} {}",
            word(&issue["kind"]),
            issue["references"]
        ));
    }
    for entry in items(&scan["checklist"]) {
        let found = join(&entry["found"], ", ");
        let (status, found) = if found.is_empty() {
            ("NONE ", found)
        } else {
            ("FOUND", format!(": {found}"))
        };
        lines.push(format!(
            "{status} [{}] {}{found}",
            word(&entry["area"]),
            word(&entry["item"])
        ))
    }
    if scan["packageManager"].is_object() {
        lines.push(format!(
            "PACKAGE MANAGER {} ({})",
            word(&scan["packageManager"]["name"]),
            word(&scan["packageManager"]["run"])
        ))
    }
    let each = |name: &str| scan[name].as_object().into_iter().flatten();
    lines.extend(
        each("commandGuesses")
            .map(|(step, c)| format!("COMMAND {step}: {} (guess, confirm)", word(c))),
    );
    if scan["testExclude"].is_object() {
        lines.push(format!(
            "COMMAND testExclude: {} ({}, guess, confirm)",
            word(&scan["testExclude"]["option"]),
            word(&scan["testExclude"]["runner"])
        ))
    }
    let reference = join(&scan["referenceOnly"], ", ");
    if !reference.is_empty() {
        lines.push(format!(
            "REFERENCE ONLY (never run without permission): {reference}"
        ))
    }
    lines.extend(
        each("capabilities")
            .map(|(name, signals)| format!("CAPABILITY {name}: {}", join(signals, "; "))),
    );
    lines.push(format!(
        "GIT default {}; key {}",
        or(word(&scan["git"]["defaultBranch"]), "?"),
        or(
            word(&scan["git"]["keyPatternGuess"]),
            "no key in recent subjects"
        )
    ));
    lines.push(format!(
        "HOOK MANAGER {}; git hooks: {}; claude hooks: {}",
        word(&scan["hooks"]["manager"]["name"]),
        or(&join(&scan["hooks"]["gitHooks"], ", "), "none"),
        items(&scan["hooks"]["claudeHooks"]).len()
    ));
    lines.extend(items(&scan["ignoredDeliveryPaths"]).iter().map(|l| {
        format!(
            "GITIGNORE hides {} (ADR 0005 commits it): propose removing",
            word(l)
        )
    }));
    lines.extend(each("instructionBlocks").map(|(agent, status)| {
        format!(
            "BLOCK {agent} {}: {}",
            agent_file(agent).unwrap().0,
            word(status)
        )
    }));
    lines
}

fn block_status(file: &str) -> &'static str {
    match fs::read_to_string(file) {
        Err(_) => "file missing",
        Ok(text) if text.contains(BLOCK_START) && text.contains(BLOCK_END) => "block present",
        Ok(_) => "no block",
    }
}
fn upsert(text: &str, block: &str) -> String {
    match (text.find(BLOCK_START), text.find(BLOCK_END)) {
        (Some(start), Some(end)) if end > start => format!(
            "{}{block}{}",
            &text[..start],
            &text[end + BLOCK_END.len()..]
        ),
        _ => format!(
            "{}{}{block}\n",
            text.trim_end(),
            if text.trim().is_empty() { "" } else { "\n\n" }
        ),
    }
}
fn write_blocks(cfg: &Value, create: bool) -> Output {
    if cfg["instructionBlocks"] == false {
        return Ok((
            0,
            "SKIP instructionBlocks is false: the project's own instructions point at the flow"
                .into(),
        ));
    }
    let mut lines = vec![];
    for agent in config::strings(cfg, "/agents") {
        let Some((file, invocation)) = agent_file(agent) else {
            lines.push(format!("SKIP unknown agent {agent}"));
            continue;
        };
        let exists = Path::new(file).exists();
        if !exists && !create {
            lines.push(format!(
                "MISSING {file}: not created (rerun with --create after the user approves)"
            ));
            continue;
        }
        let path = |name: &str| config::string(cfg, &format!("/paths/{name}"));
        let block = BLOCK
            .replace('\r', "")
            .replace("{invocation}", invocation)
            .replace("{state}", path("state"))
            .replace("{tickets}", path("tickets"))
            .replace("{evidence}", path("evidence"))
            .replace("{gotchas}", path("gotchas").trim_end_matches('/'))
            .replace("{adapters}", &format!("`reference/agents/{agent}.md`"));
        let before = if exists {
            fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?
        } else {
            String::new()
        };
        let after = upsert(&before, block.trim());
        if after == before {
            lines.push(format!("SAME {file}"));
            continue;
        }
        let parent = Path::new(file).parent().unwrap();
        fs::create_dir_all(parent)
            .and_then(|()| fs::write(file, after))
            .map_err(|e| format!("{file}: {e}"))?;
        lines.push(format!(
            "{} {file}",
            if before.is_empty() {
                "CREATED"
            } else {
                "UPDATED"
            }
        ))
    }
    Ok((0, lines.join("\n")))
}

/// Whether a configured command can start: its package script, local binary, file or program exists. It is not run.
fn resolves(
    command: &str,
    root: &Path,
    scripts: &Value,
    on_path: impl Fn(&str) -> bool,
) -> Result<String, String> {
    let filled = if command.contains("{skill}") {
        shell::fill(&command.replace("{dt}", "{dt }"), &[])?.replace("{dt }", "{dt}")
    } else {
        command.into()
    };
    let variable = re(r"^\w+=");
    let tokens: Vec<_> = re(r#""[^"]*"|\S+"#)
        .find_iter(&filled)
        .map(|t| t.as_str().trim_matches('"'))
        .filter(|t| !variable.is_match(t))
        .collect();
    let [program, rest @ ..] = tokens.as_slice() else {
        return Err("empty command".into());
    };
    let local = |name: &str| root.join("node_modules/.bin").join(name).exists();
    let words: Vec<_> = rest
        .iter()
        .copied()
        .filter(|t| !t.starts_with('-'))
        .collect();
    let first = words.first().copied();
    match *program {
        "{dt}" => match first {
            Some(name) if COMMANDS.iter().any(|(c, ..)| *c == name) => Ok(format!("dt {name}")),
            name => Err(format!("dt has no command \"{}\"", name.unwrap_or(""))),
        },
        manager @ ("npm" | "pnpm" | "yarn" | "bun") => {
            let name = if matches!(first, Some("run" | "run-script")) {
                words.get(1).copied()
            } else {
                first
            };
            match name {
                None => Ok(manager.into()),
                Some(name @ ("test" | "install" | "exec" | "dlx" | "x")) => {
                    Ok(format!("{manager} {name}"))
                }
                // why: `npm ci` and `npm i` are the manager's own commands, not scripts (fashion-store-cms retro 2).
                Some(name @ ("ci" | "i")) if first == Some(name) => Ok(format!("{manager} {name}")),
                Some(name) if !scripts[name].is_null() => Ok(format!("script {name}")),
                Some(name) if manager != "npm" && local(name) => Ok(format!("binary {name}")),
                Some(name) => Err(format!("no package script or binary \"{name}\"")),
            }
        }
        "npx" => match first {
            Some(name) if local(name) || on_path(name) => Ok(format!("binary {name}")),
            name => Err(format!(
                "{} not installed (npx would download it)",
                name.unwrap_or("the program")
            )),
        },
        program @ ("node" | "python" | "python3") => match first.filter(|f| !f.starts_with('{')) {
            None => Ok(program.into()),
            Some(file) if root.join(file).exists() => Ok(format!("file {file}")),
            Some(file) => Err(format!("file {file} not found")),
        },
        program if program.contains(['/', '\\']) && root.join(program).exists() => {
            Ok(format!("file {program}"))
        }
        program if on_path(program) => Ok(format!("program {program}")),
        program => Err(format!("{program} not on PATH")),
    }
}
fn verify(cfg: Option<Value>) -> Output {
    let Some(cfg) = cfg else {
        return Ok((
            1,
            "FAIL no delivery.config.json\nONBOARD VERIFY RED (1)".into(),
        ));
    };
    let mut checks: Vec<(bool, String)> = vec![];
    let problems = config::problems(&cfg)?;
    checks.extend(problems.iter().map(|p| (false, format!("config {p}"))));
    if problems.is_empty() {
        checks.push((true, "config matches the schema".into()))
    }
    let scripts = package().scripts;
    let mut command = |name: String, separator: &str, command: &str| {
        checks.push(match resolves(command, Path::new("."), &scripts, on_path) {
            Ok(why) => (true, format!("{name} ({why})")),
            Err(why) => (false, format!("{name}{separator}{why}")),
        })
    };
    // why: these hold an option the slice check adds to another command; on their own they do not run.
    let options = [("testExclude", "testFiles"), ("e2eExclude", "e2eSpecs")];
    let mut option_checks = vec![];
    for (name, value) in cfg["commands"].as_object().into_iter().flatten() {
        match options.iter().find(|(option, _)| option == name) {
            Some((_, target)) => option_checks.push(match config::command(&cfg, target) {
                Some(_) => (true, format!("option {name} (added to commands.{target})")),
                None => (
                    false,
                    format!("option {name}: commands.{target} is not set, so nothing uses it"),
                ),
            }),
            None => command(format!("command {name}"), ": ", word(value)),
        }
    }
    for (name, capability) in cfg["capabilities"].as_object().into_iter().flatten() {
        if capability["enabled"] == true && !word(&capability["check"]).is_empty() {
            command(
                format!("capability {name} check"),
                ": ",
                word(&capability["check"]),
            )
        }
    }
    checks.extend(option_checks);
    checks.extend(install_hooks::verify(&cfg)?);
    for agent in config::strings(&cfg, "/agents") {
        let file = agent_file(agent).map_or("?", |(file, _)| file);
        checks.push(match block_status(file) {
            _ if cfg["instructionBlocks"] == false => {
                (true, format!("block {file}: off (instructionBlocks false)"))
            }
            "block present" => (true, format!("block {file}")),
            status => (
                false,
                format!("block {agent} {file}: {status} (onboard --write-blocks)"),
            ),
        })
    }
    checks.extend(
        ignored_paths(&cfg)
            .iter()
            .map(|l| (false, format!(".gitignore hides {l} (ADR 0005: committed)"))),
    );
    let doc = config::string(&cfg, "/paths/onboarding");
    checks.push(if Path::new(doc).exists() {
        (true, doc.into())
    } else {
        (false, format!("{doc} missing (templates/onboarding.md)"))
    });
    let failures = checks.iter().filter(|(ok, _)| !ok).count();
    let mut lines: Vec<_> = checks
        .iter()
        .map(|(ok, line)| format!("{} {line}", if *ok { "OK" } else { "FAIL" }))
        .collect();
    lines.push(if failures > 0 {
        format!("ONBOARD VERIFY RED ({failures})")
    } else {
        "ONBOARD VERIFY OK".into()
    });
    Ok(((failures > 0).into(), lines.join("\n")))
}

pub fn run(cfg: Option<Value>, a: &Args, usage: &str) -> Output {
    if a.has("scan") {
        scan(cfg)
    } else if a.has("write-blocks") {
        write_blocks(
            &cfg.ok_or("no delivery.config.json: write the config first")?,
            a.has("create"),
        )
    } else if a.has("verify") {
        verify(cfg)
    } else {
        Err(usage.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        dir
    }

    #[test]
    fn paths_folders_and_wildcards() {
        let dir = folder(&[
            "docs/B-TEST.md",
            "docs/a-test.md",
            "docs/tests/x",
            "docs/adr/1.md",
            "openapi.yaml",
            "notdir",
        ]);
        let find = |patterns: &[&str]| find_paths(dir.path(), patterns);
        assert_eq!(
            find(&["docs/*test*"]),
            ["docs/B-TEST.md", "docs/a-test.md", "docs/tests/"]
        );
        assert_eq!(
            find(&["docs/adr/", "notdir/", "openapi.*", "docs/*adr*", "gone/*"]),
            ["docs/adr/", "openapi.yaml"]
        );
    }

    #[test]
    fn a_command_resolves_without_being_run() {
        let dir = folder(&["node_modules/.bin/jest", "tools/check.py", "gradlew"]);
        let scripts = json!({"lint": "eslint ."});
        let check = |c: &str| resolves(c, dir.path(), &scripts, |p| p == "cargo");
        for (command, why) in [
            ("npm run lint -- --fix", "script lint"),
            ("yarn jest {files}", "binary jest"),
            ("npm test", "npm test"),
            ("npm ci", "npm ci"),
            ("pnpm i --frozen-lockfile", "pnpm i"),
            ("npx --no jest", "binary jest"),
            ("CI=1 python tools/check.py", "file tools/check.py"),
            ("node {files}", "node"),
            ("cargo test", "program cargo"),
            ("./gradlew test", "file ./gradlew"),
            ("{dt} related-tests --run {files}", "dt related-tests"),
        ] {
            assert_eq!(check(command).as_deref(), Ok(why), "{command}");
        }
        for (command, why) in [
            ("", "empty command"),
            ("npm run gone", "no package script"),
            ("npm run jest", "no package script"),
            ("npm run ci", "no package script"),
            ("npx tsc", "npx would download it"),
            ("node gone.js", "not found"),
            ("nope", "not on PATH"),
            ("{dt} gone", "no command \"gone\""),
        ] {
            assert!(check(command).unwrap_err().contains(why), "{command}");
        }
    }

    #[test]
    fn a_block_replaces_only_its_own_text() {
        let block = format!("{BLOCK_START}\nnew\n{BLOCK_END}");
        assert_eq!(upsert("", &block), format!("{block}\n"));
        assert_eq!(upsert("# A\n\n\n", &block), format!("# A\n\n{block}\n"));
        assert_eq!(
            upsert(&format!("a\n{BLOCK_START}old{BLOCK_END}\r\nb"), &block),
            format!("a\n{block}\r\nb")
        );
    }
}
