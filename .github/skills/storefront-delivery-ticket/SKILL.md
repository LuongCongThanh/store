---
name: storefront-delivery-ticket
description: Deliver or resume one storefront ticket end to end, spec through a PR into dev, by running the pinned delivering-tickets skill with this repository's rules on top; also onboards or updates delivering-tickets here. Use it instead of delivering-tickets whenever the user names a ticket to work on in this repository ("làm ticket 60", "làm tiếp 60-catalog-listing-results", "deliver docs/supporting/plan/tasks/todo/<NN-slug>/spec.md"). A code review with no ticket to deliver is out of scope.
argument-hint: '<ticket path or NN-slug> [spec|plan|code|verify|review|ship|publish] [--lite|--full] | --onboard | --update'
version: 0.3.0
---

# storefront-delivery-ticket

The **base** skill `delivering-tickets` holds the whole flow: phases, gates, state, `dt`. This file adds only what the storefront changes. Where the two differ, this file wins; everywhere else, the base.

## Base

1. The base is vendored at [`.agents/skills/delivering-tickets/`](../../../.agents/skills/delivering-tickets/SKILL.md), byte-identical to the release `skills-lock.json` pins (ADR 0002). Read its `SKILL.md` and run it as written, with `<skill>` meaning that folder: never this one, and never a global install such as `~/.agents/skills/delivering-tickets/`.
2. Locate a `dt` whose `dt --version` matches `ref` of `delivering-tickets` in `skills-lock.json` (the base's `bin/`, then `PATH`). With an executable outside this repository, set `DT_SKILL_ROOT` to the resolved `.agents/skills/delivering-tickets` for the run. A missing or mismatched runtime → install that release; the pin stays.
3. `--update` → follow [Update](references/project-integration.md#update) and stop. The vendored folder changes only there, never through a global `dt update`.

## Storefront rules

**This file reaches every phase.** Config `paths.overlay` names it, so the base's `start-run` prints `READ` for it even when the base skill was started directly.

**Start.**

1. Read `AGENTS.md`, `CONTRIBUTING.md` and `docs/agents/issue-tracker.md`. Resolve the input to exactly one local ticket. Read its requirements, plan, report, handoff and current diff. Inspect the branch, worktrees and dirty files, and treat every file outside this ticket as the user's.
2. Require `ready-for-agent` with every `blocked-by` at `done`, or resume the same claimed ticket after checking its PR and artifacts. Wayfinder follows the tracker's decision workflow. A `todo` ticket stays `todo`: clarify it with `storefront-workflow`. A GitHub `#NN` names a PR here: resolve its linked local ticket first.
3. Read [project integration](references/project-integration.md) for artifact ownership, delivery target, Git and publish. Under `AGENT_RUN`, follow `docs/agents/runner.md` and the assigned phase: the runner owns orchestration, ticket writes and Git, so apply project rules without starting a second `dt` run.
4. Missing `delivery.config.json` or `--onboard`: follow the base's onboarding with [the configuration seed](delivery.config.example.json) and [Onboarding](references/project-integration.md#onboarding). The seed is a proposal: inspect actual scripts, tools and paths before applying it. Keep `paths.overlay` on this file, keep project hooks and finish with `dt onboard --verify`. Without a ticket, stop at that result.
5. Run the base's `start-run` with the full ticket slug as key and the actual host. Follow its `DT`, `READ` and `DOCS` output. A requested phase is a destination: every phase on the way still meets its criteria and gates.

**Rules by scope.** Read `docs/canonical/conventions/code-conventions.md` before planning files and load its mapped `.claude/rules/` for the changed paths. A rule/code disagreement affecting public API or domain behavior goes to the user.

| Change                             | Read before planning or implementing                                                                                                                                         |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| App code or dependencies           | `docs/canonical/architecture/README.md`; ADR 0003 for route ownership, ADR 0004 for backend integration and ADR 0005 for endpoint/request placement in `docs/canonical/adr/` |
| API, DTO, schema, query or auth    | `docs/canonical/architecture/api-integration.md`; mapped data rules; current generated contract and route-owned consumers                                                    |
| UI, motion, layout or browser flow | `DESIGN.md`, `docs/agents/ui-workflow.md`, then `fashion-storefront-ui-director`; check affected states, keyboard/focus and both locales                                     |
| Tests or seams                     | `docs/canonical/testing/strategy.md`, `docs/canonical/testing/traceability.md`, `.claude/rules/process/testing.md`; use `vitest` for Vitest changes                          |
| Domain terms or business decisions | `GLOSSARY.md` when present and the topic's owner document linked from `docs/README.md`                                                                                       |
| Skills or instructions             | `writing-for-agents`; edit canonical `.agents/skills/` and copy each changed project skill over its mirrors, references included                                             |

Next.js changes also read the relevant guide under `node_modules/next/dist/docs/` before code. Verify every referenced path in the checkout. Project rules stay binding when the matching optional base capability is off.

**Plan.** `plan-task` writes the repository plan in both modes; every AC maps to a vertical slice and a meaningful test seam. Implement with `feature`; this file and `AGENTS.md` win over stale permission wording in companions.

**Verify.** Focused checks first, then the root checks `CONTRIBUTING.md`, scoped rules and the runner require; the base's ticket-only test selection never replaces a required project gate. E2E runs when a browser flow or E2E infrastructure changes. Record exact commands, results and unverified behavior.

- **CI environment.** Build with `pnpm build:ci` (the gate's `build` script): it takes the `env` of CI job `build` from `.github/workflows/ci.yml`, then runs `check:no-msw`, so `.env.local` and its MSW stay out. A Playwright run against a build takes job `production-browser`: `pnpm exec tsx scripts/ci-env.ts production-browser -- <command>`.
- **Ports.** Before Playwright, confirm the ports in `e2e/support/playwright-base.ts` (`E2E_PORTS`) are free. A port held by a process this run did not start stays held: report it and use another port.
- **Evidence.** Record E2E evidence from a warm dev server: a cold compile right after `pnpm build` flakes ([gotcha](../../../docs/supporting/delivery/gotchas/e2e.md)). Run `pnpm exec prettier --write evidence/<KEY>/` before the gate's `docs:check`, and cite only paths that exist in the ticket commit; a deleted scratch probe fails `docs:check`.
- **Repro commands.** A reproduction that writes Git state (hooks, config, commits) runs against a scratch repository through `GIT_DIR`, and shows red there before the fix.

**Review.** Standards and Spec separately, reading the assertions that prove each AC. Follow the base's review isolation, record the actual mode, fix verified in-scope findings and refresh evidence after changes.

**Ship and publish.** The base's ship and publish phases with the [Git and publish](references/project-integration.md#git-and-publish) adaptations. The report names the PR, the canonical report, AC evidence, remaining findings and the next action. Ticket retros land in `docs/supporting/delivery/retro/tickets/` and pass `pnpm docs:check` like any doc; write them in Vietnamese (config `language`).

**Agents.** Claude Code and Copilot start this skill as `/storefront-delivery-ticket <KEY>`, Codex as `$storefront-delivery-ticket <KEY>`; the instruction block in `AGENTS.md`, `CLAUDE.md` and `.github/copilot-instructions.md` says the same. `dt onboard --write-blocks` would replace those blocks with the base's template, which names `delivering-tickets`: after running it, restore this skill's name in all three.

## Retro

Each published ticket leaves a ticket retro and a one-line note in `.delivery/retro-queue.md` (base phase 7, _Ticket retro_). The periodic retro follows the base's `reference/retro.md`; sort each lesson by where it belongs (base ADR 0006):

- A trap of this repository → `docs/supporting/delivery/gotchas/<topic>.md` (config `paths.gotchas`; `start-run` prints `READ` for each file in code, verify and review), or a fix in the project itself (script, test, config).
- A storefront rule the flow must follow → this file, with a `CHANGELOG.md` entry and a version bump.
- A flaw in the flow that any project would hit → an issue or PR on `LuongCongThanh/delivery-ticket`; it reaches this repository through a release adopted by [Update](references/project-integration.md#update).

Edit this skill only under `.agents/skills/storefront-delivery-ticket/` (Codex reads it there), then copy the whole folder over `.claude/skills/storefront-delivery-ticket/` (Claude Code) and `.github/skills/storefront-delivery-ticket/` (Copilot) in the same commit, and compare with `diff -r`. The copies are real folders, not symlinks: a Windows checkout without symlink support turns a symlink into a text file, and the agent would not load the skill.
