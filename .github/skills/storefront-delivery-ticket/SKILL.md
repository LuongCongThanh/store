---
name: storefront-delivery-ticket
description: Deliver or resume a storefront ticket (`NN-slug` or ticket path) through a PR into dev; onboard or update delivering-tickets for this repository.
argument-hint: '<ticket path or NN-slug> [spec|plan|code|verify|review|ship|publish] [--lite|--full] | --onboard | --update'
---

# Storefront ticket delivery

Project overlay for [delivering-tickets](../delivering-tickets/SKILL.md). Read that skill and the phase files its CLI prints; this overlay wins where the two differ, and upstream governs everything else. Change the upstream folder only through [Update](references/project-integration.md#update).

## Start

1. Read `AGENTS.md`, `CONTRIBUTING.md` and `docs/agents/issue-tracker.md`. Resolve the input to exactly one local ticket. Read its requirements, plan, report, handoff and current diff. Inspect the branch, worktrees and dirty files, and treat every file outside this ticket as the user's.
2. Require `ready-for-agent` with every `blocked-by` at `done`, or resume the same claimed ticket after checking its PR and artifacts. Wayfinder follows the tracker's decision workflow. A `todo` ticket stays `todo`: clarify it with `storefront-workflow`. A GitHub `#NN` names a PR here: resolve its linked local ticket first.
3. Read [project integration](references/project-integration.md) for artifact ownership, delivery target, Git and publish. Under `AGENT_RUN`, follow `docs/agents/runner.md` and the assigned phase: the runner owns orchestration, ticket writes and Git, so apply project rules without starting a second `dt` run.
4. `--update` → follow [Update](references/project-integration.md#update) and stop.
5. Interactive delivery: locate a `dt` whose `dt --version` matches `ref` of `delivering-tickets` in `skills-lock.json` (upstream skill `bin/`, then `PATH`). With an executable outside this repository, set `DT_SKILL_ROOT` to the resolved `.agents/skills/delivering-tickets` for the run. A missing or mismatched runtime → install that release; the pin stays.
6. Missing `delivery.config.json` or `--onboard`: follow upstream onboarding with [the configuration seed](delivery.config.example.json) and [Onboarding](references/project-integration.md#onboarding). The seed is a proposal: inspect actual scripts, tools and paths before applying it. Keep `paths.overlay` on this file, keep project hooks and finish with `dt onboard --verify`. Without a ticket, stop at that result.
7. Run upstream `start-run` with the full ticket slug as key and the actual host. Follow its `DT`, `READ` and `DOCS` output. A requested phase is a destination: every phase on the way still meets its criteria and gates.

## Rules by scope

Read `docs/canonical/conventions/code-conventions.md` before planning files and load its mapped `.claude/rules/` for the changed paths. A rule/code disagreement affecting public API or domain behavior goes to the user.

| Change                             | Read before planning or implementing                                                                                                                                         |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| App code or dependencies           | `docs/canonical/architecture/README.md`; ADR 0003 for route ownership, ADR 0004 for backend integration and ADR 0005 for endpoint/request placement in `docs/canonical/adr/` |
| API, DTO, schema, query or auth    | `docs/canonical/architecture/api-integration.md`; mapped data rules; current generated contract and route-owned consumers                                                    |
| UI, motion, layout or browser flow | `DESIGN.md`, `docs/agents/ui-workflow.md`, then `fashion-storefront-ui-director`; check affected states, keyboard/focus and both locales                                     |
| Tests or seams                     | `docs/canonical/testing/strategy.md`, `docs/canonical/testing/traceability.md`, `.claude/rules/process/testing.md`; use `vitest` for Vitest changes                          |
| Domain terms or business decisions | `GLOSSARY.md` when present and the topic's owner document linked from `docs/README.md`                                                                                       |
| Skills or instructions             | `writing-for-agents`; edit canonical `.agents/skills/` and synchronize selected mirrors including references                                                                 |

Next.js changes also read the relevant guide under `node_modules/next/dist/docs/` before code. Verify every referenced path in the checkout. Project rules stay binding when the matching optional upstream capability is off.

## Phase completion

- **Plan:** `plan-task` writes the repository plan in both modes; every AC maps to a vertical slice and a meaningful test seam. Implement with `feature`; this overlay and `AGENTS.md` win over stale permission wording in companions.
- **Verify:** focused checks first, then the root checks `CONTRIBUTING.md`, scoped rules and the runner require; upstream ticket-only test selection never replaces a required project gate. E2E runs when a browser flow or E2E infrastructure changes. Record exact commands, results and unverified behavior.
- **Review:** Standards and Spec separately, reading the assertions that prove each AC. Follow upstream review isolation, record the actual mode, fix verified in-scope findings and refresh evidence after changes.
- **Ship and publish:** upstream phases 6–7 with the [Git and publish](references/project-integration.md#git-and-publish) adaptations. The report names the PR, the canonical report, AC evidence, remaining findings and the next action.
