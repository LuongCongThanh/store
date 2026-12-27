# Changelog

All changes to this skill. Versions follow semver; the `version` in `SKILL.md` frontmatter matches the latest entry.

## 0.4.0

### Changed: delivering-tickets 0.7.0

- Runs on the vendored `delivering-tickets` 0.7.0. No storefront rule changes: the overlay neither repeats nor contradicts the new text.
- _Every phase_: at a clear point `dt` prints `CLEAR NOW` when a Claude Code session is over 120k tokens; the agent then asks the user to `/clear` and run the ticket again.
- _Plan, verify, review_: `transition-state` runs the checks of the phase it leaves, so they are no longer separate calls; a red one refuses the move.
- _Code_: `slice-gate --handoff` closes the slice when its checks are green and makes the next ready one `currentSlice`.
- _Ship and publish_: with `auto-dev-routine` on `PATH`, the base uses it to start tickets and to open and follow PRs. It never merges here.

## 0.3.0

### Changed: delivering-tickets 0.6.3

- Runs on the vendored `delivering-tickets` 0.6.3 (0.6.2 and 0.6.3 together). No storefront rule changes: the overlay neither repeats nor contradicts the new text.
- _Plan_: the base now lists the test data every check needs, browser checks included, and reads the project gotchas before `test-design.json`; G1 asks about that data.
- _Verify_: a note in the ticket's own file after full verify keeps `check-verification` OK, and an evidence-map key matches a title holding `[TC-…]` anywhere.
- _Ship_: after a rebase onto `dev`, `check-ship` no longer counts the commits of `dev` as foreign.

## 0.2.0

### Changed: delivering-tickets 0.6.1 and the lessons of retro 1

- Runs on the vendored `delivering-tickets` 0.6.1: every published ticket writes a ticket retro under `docs/supporting/delivery/retro/tickets/` and a one-line note in the retro queue; code ships only after the two-axis review is reported in report section 4.
- _Verify_ adds four rules from retro 1: builds run through `pnpm build:ci` (the gate's `build` script), which takes the CI job's `env` from `ci.yml`; ports in `E2E_PORTS` are checked first; E2E evidence comes from a warm dev server, `evidence/<KEY>/` is formatted before `docs:check` and cites only committed paths; Git reproductions run against a scratch repository through `GIT_DIR`.
- _Ship and publish_: ticket retros are Vietnamese docs that pass `pnpm docs:check`.
- Project integration: a new worktree installs dependencies before its first commit, so Husky hooks run; commitlint reads a `.claude/` path in a commit message as a tool name.

## 0.1.0

### Changed: a versioned overlay for all three agents

- Runs on the vendored `delivering-tickets` 0.6.0 that `skills-lock.json` pins (ADR 0002); a global install of the base is never used, and `--update` is the only way the vendored folder changes.
- `SKILL.md` is split into _Base_, _Storefront rules_ and _Retro_. The rules are unchanged; they name the base's phases (plan, verify, review, ship, publish) instead of its numbers.
- The base is linked by its `.agents/skills/` path, so the link works from every copy of this skill.
- The `.claude/skills/` and `.github/skills/` copies are real folders. The Claude Code copy was a symlink, which a Windows checkout without symlink support writes as a text file: Claude Code did not load the skill.
- The instruction blocks in `AGENTS.md`, `CLAUDE.md` and `.github/copilot-instructions.md` name this skill, with the invocation of each agent.
- _Retro_ sorts lessons three ways: storefront traps to `docs/supporting/delivery/gotchas/`, storefront rules to this skill, flow flaws to `LuongCongThanh/delivery-ticket`.
