# Changelog

All changes to this skill. Versions follow semver; the `version` in `SKILL.md` frontmatter matches the latest entry.

## 0.1.0

### Changed: a versioned overlay for all three agents

- Runs on the vendored `delivering-tickets` 0.6.0 that `skills-lock.json` pins (ADR 0002); a global install of the base is never used, and `--update` is the only way the vendored folder changes.
- `SKILL.md` is split into _Base_, _Storefront rules_ and _Retro_. The rules are unchanged; they name the base's phases (plan, verify, review, ship, publish) instead of its numbers.
- The base is linked by its `.agents/skills/` path, so the link works from every copy of this skill.
- The `.claude/skills/` and `.github/skills/` copies are real folders. The Claude Code copy was a symlink, which a Windows checkout without symlink support writes as a text file: Claude Code did not load the skill.
- The instruction blocks in `AGENTS.md`, `CLAUDE.md` and `.github/copilot-instructions.md` name this skill, with the invocation of each agent.
- _Retro_ sorts lessons three ways: storefront traps to `docs/supporting/delivery/gotchas/`, storefront rules to this skill, flow flaws to `LuongCongThanh/delivery-ticket`.
