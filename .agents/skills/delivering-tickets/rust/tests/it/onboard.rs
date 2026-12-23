//! Onboarding: scan, instruction blocks, verify.
use crate::common::*;
use serde_json::{json, Value};

const PACKAGE: &str = r#"{"scripts":{"lint":"eslint .","typecheck":"tsc","test":"jest","test:e2e":"playwright test","dev":"next dev","db:reset":"x","seed":"x","deploy":"x"},
"dependencies":{"next-intl":"1"},"devDependencies":{"jest":"1","@playwright/test":"1","typescript":"5"}}"#;

#[test]
fn scan() {
    let empty = Project::new(Value::Null, &[]);
    golden("onboard/scan empty", &empty, &["onboard", "--scan"]);
    let hooks = json!({"hooks":{"Stop":[{"hooks":[{"type":"command","command":"own-stop"}]}],"PostToolUse":[{"matcher":"Edit","hooks":[{"command":"fmt"}]}]}});
    let p = Project::new(
        json!({"paths":{"evidence":"proof/"}}),
        &[
            ("package.json", PACKAGE), ("yarn.lock", ""), ("CLAUDE.md", "# x\n"), ("AGENTS.md", "<!-- delivering-tickets:start -->\n<!-- delivering-tickets:end -->\n"),
            (".claude/rules/a.md", "x"), (".claude/rules/b.txt", "x"), (".claude/settings.json", &hooks.to_string()), (".codex/hooks.json", "{}"),
            ("docs/testing/x.md", "x"), ("docs/test-plan.md", "x"), ("docs/11-NAMING_CONVENTIONS.md", "x"), ("docs/adr/0001.md", "x"),
            ("jest.config.js", "x"), ("tsconfig.json", "{}"), (".husky/pre-commit", "npx lint-staged\n"), (".husky/_/x", "x"), ("openapi.yaml", "x"),
            (".env.local", "NEXT_PUBLIC_API_BASE_URL=https://secret.example\nTOKEN=abc\n"), (".mcp.json", r#"{"mcpServers":{"atlassian":{},"github":{}}}"#),
            (".gitignore", "node_modules\n/.delivery/\nproof/**\n# docs/tickets\n!docs/tickets\n.delivery-old\n"),
        ],
    );
    for subject in ["SHOP-1: a", "SHOP-2: b", "OPS-3: c"] {
        p.commit(subject);
    }
    golden("onboard/scan full", &p, &["onboard", "--scan"]);
    p.dt(&["onboard", "--scan"]).lacks("secret.example");
}

#[test]
fn scan_reads_the_package_manager_from_the_lock_file() {
    for (lock, run) in [
        ("pnpm-lock.yaml", "pnpm"),
        ("bun.lock", "bun run"),
        ("package-lock.json", "npm run"),
        ("", "npm run"),
    ] {
        let p = Project::bare(&[("package.json", r#"{"scripts":{"test":"x"}}"#)]);
        if !lock.is_empty() {
            p.write(lock, "");
        }
        p.dt(&["onboard", "--scan"])
            .code(0)
            .has(&format!("COMMAND test: {run} test (guess, confirm)"));
    }
}

#[test]
fn write_blocks() {
    let p = Project::new(
        json!({"agents":["claude","codex","copilot"],"paths":{"tickets":"docs/work"}}),
        &[("CLAUDE.md", "# Project\n\nown rules\n")],
    );
    golden(
        "onboard/blocks without create",
        &p,
        &["onboard", "--write-blocks"],
    );
    golden(
        "onboard/blocks with create",
        &p,
        &["onboard", "--write-blocks", "--create"],
    );
    let block = p.read("AGENTS.md");
    p.write("AGENTS.md", "# Top\n\n<!-- delivering-tickets:start -->\nold\n<!-- delivering-tickets:end -->\n\n## Tail\n");
    p.dt(&["onboard", "--write-blocks"])
        .code(0)
        .line("UPDATED AGENTS.md")
        .line("SAME CLAUDE.md");
    assert_eq!(
        p.read("AGENTS.md"),
        format!("# Top\n\n{}\n\n## Tail\n", block.trim_end())
    );
    let bare = Project::bare(&[]);
    golden(
        "onboard/blocks without config",
        &bare,
        &["onboard", "--write-blocks"],
    );
    golden("onboard/usage", &bare, &["onboard"]);
}

#[test]
fn verify_is_green_only_when_everything_is_in_place() {
    let config = json!({"agents":["claude"],"commands":{"test":"npm run unit","lintFiles":"{dt} related-tests {files}",
        "testFiles":"npm run unit -- {files}","testExclude":"-t \"^(?!.*({pattern}))\"","e2eExclude":"--grep-invert \"{pattern}\""},
        "capabilities":{"boundaries":{"enabled":true,"check":"{dt} check-boundaries"},"i18n":{"enabled":false,"check":"nope"}}});
    let p = Project::new(
        config.clone(),
        &[("package.json", r#"{"scripts":{"unit":"x"}}"#)],
    );
    let cache = p.root.parent().unwrap().join("cache").display().to_string();
    let dt = |args: &[&str]| p.dt_env(args, &[("DT_CACHE_DIR", &cache)]);
    dt(&["onboard", "--verify"])
        .code(1)
        .line("OK config matches the schema")
        .line("OK command test (script unit)")
        .line("OK command lintFiles (dt related-tests)")
        .line("OK capability boundaries check (dt check-boundaries)")
        .line("OK option testExclude (added to commands.testFiles)")
        .line("FAIL option e2eExclude: commands.e2eSpecs is not set, so nothing uses it")
        .line("FAIL hook file .delivery/hooks/dt.sh missing (install-hooks --write)")
        .line("FAIL block claude CLAUDE.md: file missing (onboard --write-blocks)")
        .lacks("i18n");
    let mut config = config;
    config["commands"]["e2eSpecs"] = json!("npm run unit -- {specs}");
    p.write("delivery.config.json", pretty(&config));
    dt(&["install-hooks", "--write"]).code(0);
    dt(&["onboard", "--write-blocks", "--create"]).code(0);
    p.write("docs/delivery/onboarding.md", "x");
    dt(&["onboard", "--verify"])
        .code(0)
        .line("ONBOARD VERIFY OK")
        .has("OK hook runtime dt ");
    p.dt_env(
        &["onboard", "--verify"],
        &[("DT_CACHE_DIR", &format!("{cache}2"))],
    )
    .code(1)
    .has("is not set up on this machine: run sh");
    p.write(".gitignore", "evidence/\n");
    dt(&["onboard", "--verify"])
        .code(1)
        .line("ONBOARD VERIFY RED (1)")
        .has(".gitignore hides evidence/");
    Project::bare(&[])
        .dt(&["onboard", "--verify"])
        .code(1)
        .line("FAIL no delivery.config.json");
}

/// fashion-store-cms retro 2: its overlay skill is the agents' pointer (ADR 0007), and `npm ci` was "no package script".
#[test]
fn verify_respects_projects_without_instruction_blocks() {
    let config = json!({"agents":["claude","codex"],"instructionBlocks":false,
        "commands":{"install":"npm ci","test":"npm test"}});
    let p = Project::new(
        config,
        &[
            ("package.json", r#"{"scripts":{}}"#),
            ("CLAUDE.md", "# Rules\n"),
        ],
    );
    let cache = p.root.parent().unwrap().join("cache").display().to_string();
    let dt = |args: &[&str]| p.dt_env(args, &[("DT_CACHE_DIR", &cache)]);
    dt(&["onboard", "--verify"])
        .line("OK config matches the schema")
        .line("OK command install (npm ci)")
        .line("OK block CLAUDE.md: off (instructionBlocks false)")
        .line("OK block AGENTS.md: off (instructionBlocks false)")
        .lacks("FAIL block");
    dt(&["onboard", "--write-blocks", "--create"])
        .code(0)
        .has("SKIP instructionBlocks is false");
    assert_eq!(
        std::fs::read_to_string(p.path("CLAUDE.md")).unwrap(),
        "# Rules\n"
    );
    assert!(!p.path("AGENTS.md").exists());
}

/// Projects set up before the skill moved to Rust name scripts that no longer exist.
#[test]
fn old_script_commands_are_reported_with_their_replacement() {
    let p = Project::new(
        json!({"capabilities":{"i18n":{"enabled":true,"check":"node {skill}/capabilities/i18n/scripts/check-i18n-keys.mjs --since x"}},
            "projectScripts":[{"name":"a","command":"node \"{skill}/capabilities/real-api/scripts/api.mjs\" get /x"}]}),
        &[],
    );
    for args in [
        &["onboard", "--verify"][..],
        &["start-run", "--key", "PROJ-1"],
    ] {
        p.dt(args)
            .code(1)
            .has("capabilities.i18n.check: the skill has no Node.js scripts any more")
            .has("with `{dt} check-i18n-keys`")
            .has("projectScripts[0].command")
            .has("with `{dt} api`");
    }
}

#[test]
fn audit_detects_conflicting_test_commands_without_copying_instructions() {
    let p = Project::new(
        Value::Null,
        &[
            ("AGENTS.md", "Use pnpm test\n"),
            ("CLAUDE.md", "Run npm test TOKEN=private\n"),
            (".github/skills/qa/SKILL.md", "qa"),
        ],
    );
    p.dt(&["onboard", "--scan"])
        .code(0)
        .has("TEST_MANAGER_CONFLICT")
        .has("AGENTS.md:1")
        .has("CLAUDE.md:1")
        .has(".github/skills/qa")
        .lacks("TOKEN=private");
}
