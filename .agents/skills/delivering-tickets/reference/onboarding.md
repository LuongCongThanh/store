# Onboarding (first run in a project, or `--onboard`)

Goal: fit the flow to the project by reusing what it already has, creating only what is missing, within the authorized setup scope. Main session.

## Steps

1. **Installation.** Run `<dt> install --check`. For a missing skill link on the active host, preview `<dt> install` and apply with `--apply` after approval. Treat other hosts and unused companions as inventory. Resolve companions at point of use per `reference/runtime.md`. Report `DUPLICATE` without removing copies. On `AMBIGUOUS` ask which manager to keep before changing installations.
2. **Scan.** Run `<dt> onboard --scan` from the project root. Read the summary on stderr and inspect `audit`, command guesses and capability signals in the JSON on stdout. Capture large output in a temporary file outside the project. Use [the checklist](onboarding-checklist.md) to select files needing judgment.
3. **Classify** every checklist item as *exists, use* / *exists, needs adapting* / *missing, will create*, with the reason. For:
   - **Project scripts:** a script that does what a flow step needs (lint, format, typecheck, test one file, i18n check, boundary check, commit-message check) is used for that step and goes to `projectScripts` / `commands`; one that does not fit is left out, and the skill's own command is used. Destructive or environment-touching scripts (`seed`, `deploy`, `db:*`, `release`) are listed as *reference only*, never run without per-run permission.
   - **Capabilities:** on / off per *When it applies* in the `CAPABILITY.md` of each one with signals, with the tool chosen by the tool order of `reference/capabilities.md`.
   - **Hooks:** for each guard in `hook-templates/` (ADR 0003), the project's existing hook that overlaps it, compared side by side (what each blocks, how it is configured, which is stricter or clearer), with a recommendation: keep the project's / use the skill's / merge. No overlap → install the skill's.
   - **Docs:** the project's standards, test docs, naming and E2E conventions, glossary, ADR folder, retro folder, PR template → their paths go to config `docs` / `paths`.
   - **Agents:** `agents` defaults to the agents found on the machine.
   - **Audit** `audit.findings` and `audit.projectSkills` from the scan. Inspect each cited line for context, including scoped exceptions. Compare all hosts’ test commands, package manager lockfiles, Git permissions and hooks. Identify conflicting or repeated rules and missing verification commands. Show severity, source locations, impact and proposed owner of each shared rule. Match repeated tasks to existing skills or capabilities before proposing additions. Use [verification rules](verification.md) to propose path checks only for relevant changes.
4. **Resolve the table** using prior authorization and project conventions. Proceed with routine project-local configuration for the requested setup. Group uncovered changes to hooks, persistent agent instructions, installations, permissions or conflicting project rules into one decision before those writes.
5. **Write** within that scope:
   - `delivery.config.json` (schema `<skill>/config/delivery.config.schema.json`);
   - `docs/delivery/onboarding.md` from `templates/onboarding.md`: the classified table, the decisions, the skill version used;
   - the hooks (`hook-templates/HOOKS.md`): `<dt> install-hooks --guards <list> [--agent-hooks claude]` prints the plan; rerun with `--write` (and `--merge` for each overlap the user chose to merge, `--upgrade` to move an existing pin or replace Node.js hooks). Commit the hook folder; every other clone runs `sh <paths.hooks>/dt.sh setup` once. `guards.gitHooks` in the config lists the guards taken from the skill;
   - the agent instruction blocks: `<dt> onboard --write-blocks` writes `templates/agent-block.md` between `<!-- delivering-tickets:start -->` and `<!-- delivering-tickets:end -->` in the instruction file of each agent in `agents` (`CLAUDE.md`, `AGENTS.md`, `.github/copilot-instructions.md`); `--create` only for the missing files the user approved. A project whose own instructions already point at the flow (an overlay skill in `paths.overlay`) sets `"instructionBlocks": false` instead: onboard then neither writes nor requires the blocks;
   - missing folders only when approved: `docs/delivery/gotchas/`, the retro folder, the glossary file.
   - when the repo has never run `setup-matt-pocock-skills`, resolve it using [the companion rule](runtime.md) and apply the approved setup. Reuse the selected glossary and ADR folder.
6. **Verify:** `<dt> onboard --verify` (config matches the schema, every command and capability check resolves to a script, binary, file or program — none is run —, the git hooks are wired and their dt is ready, instruction blocks present, `.gitignore` hides no committed delivery folder, the onboarding doc exists). Report the result, then return to SKILL.md → *Start of every run*.

## Re-onboarding

`--onboard` on a configured project re-runs the scan and shows only the differences (new tools, removed files, new agents, new capability signals). Instruction blocks are rewritten only between their markers; project-owned hooks are never overwritten, only compared, and the pinned hook version moves only with `--upgrade`.
