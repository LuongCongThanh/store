---
name: storefront-delivery-ticket
description: Deliver or resume a local storefront ticket through a PR into dev; onboard or update delivery-ticket with this repository's tracker, architecture, UI and verification rules.
argument-hint: '<ticket path or NN-slug> [spec|plan|code|verify|review|ship|done] [--lite|--full] | --onboard | --update'
---

# Storefront ticket delivery

Project overlay for [delivering-tickets](../delivering-tickets/SKILL.md). Read that skill and its current phase references, then apply this overlay where project behavior differs. Inherit its diagnosis, lite/full modes, slices, source fingerprints, respec, test design, evidence, two-axis review, gates, resume and retro. Keep the upstream source unchanged.

## Start

1. Read `AGENTS.md`, `CONTRIBUTING.md` and `docs/agents/issue-tracker.md`. Resolve the input to an existing local ticket; a number must identify exactly one ticket. Read its requirements, plan, report, handoff and current diff. Inspect branch, worktrees and dirty files; preserve work outside this ticket.
2. Require `ready-for-agent` with every `blocked-by` resolved to `done`, or resume the same claimed task after checking its PR and artifacts. Wayfinder follows the tracker's decision workflow. A ticket in `todo` stays there: use `storefront-workflow` to clarify it. A GitHub `#NN` identifies a PR here; resolve its linked local ticket first.
3. Read [project integration](references/project-integration.md) for artifact ownership, Git permissions and phase differences. Under `AGENT_RUN`, follow `docs/agents/runner.md` and the assigned phase; the runner retains orchestration, ticket writes and Git. Apply the relevant project rules without starting a second `dt` run.
4. In interactive delivery, locate the installed `dt` v0.5.0 executable (upstream skill `bin/`, then `dt` on `PATH`). With an external executable, set `DT_SKILL_ROOT` to the resolved `.agents/skills/delivering-tickets` directory for this run. Check `dt --version`; resolve a missing or incompatible runtime through upstream installation while preserving the source pin.
5. Missing `delivery.config.json` or `--onboard`: follow upstream onboarding with [the configuration seed](delivery.config.example.json) and the integration reference. Inspect actual scripts, tools and paths before applying it. The seed is a proposal, not active configuration. Set `paths.overlay` to this file, retain project hooks, and run `dt onboard --verify` after setup. Without a ticket, finish with that result.
6. Run upstream `start-run` with the full ticket slug as key and the actual host. Follow its `DT`, `READ` and `DOCS` output. Complete each phase's criteria before transitioning; a requested phase is a destination, not permission to skip checks or decisions.

## Rules by scope

Read `docs/canonical/conventions/code-conventions.md` before planning files; load its mapped `.claude/rules/` for the changed paths. Resolve rule/code disagreements affecting public API or domain behavior with the user.

| Change                             | Read before planning or implementing                                                                                                                                         |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| App code or dependencies           | `docs/canonical/architecture/README.md`; ADR 0003 for route ownership, ADR 0004 for backend integration and ADR 0005 for endpoint/request placement in `docs/canonical/adr/` |
| API, DTO, schema, query or auth    | `docs/canonical/architecture/api-integration.md`; mapped data rules; current generated contract and route-owned consumers                                                    |
| UI, motion, layout or browser flow | `DESIGN.md`, `docs/agents/ui-workflow.md`, then `fashion-storefront-ui-director`; check affected states, keyboard/focus and both locales                                     |
| Tests or seams                     | `docs/canonical/testing/strategy.md`, `docs/canonical/testing/traceability.md`, `.claude/rules/process/testing.md`; use `vitest` for Vitest changes                          |
| Domain terms or business decisions | `GLOSSARY.md` when present and the topic's owner document linked from `docs/README.md`                                                                                       |
| Skills or instructions             | `writing-for-agents`; edit canonical `.agents/skills/` and synchronize selected mirrors including references                                                                 |

Next.js changes also read the relevant installed guide under `node_modules/next/dist/docs/` before code. Verify referenced paths in the checkout. Project rules remain binding when the corresponding optional upstream capability is off.

## Phase completion

- Plan with `plan-task` before implementation: every AC maps to a vertical slice and a meaningful test seam. Both modes retain the repository plan. Follow `feature` during implementation; this overlay and `AGENTS.md` govern over stale permission wording in companions.
- Run focused checks first, then root checks required by `CONTRIBUTING.md`, scoped rules and the runner when applicable. Upstream ticket-only test selection does not replace required project gates. Run E2E when browser flow or E2E infrastructure changes. Record exact commands, results and unverified behavior.
- Review Standards and Spec separately, inspecting assertions proving each AC. Follow upstream review isolation, record the actual mode, fix verified findings in scope and refresh evidence after changes.
- Ship within the session's Git authorization and the integration reference. On entry or resume at CLI phase `done`, follow the phase 7 checks in [Git and completion](references/project-integration.md#git-and-completion) before reporting delivery. Report the PR, canonical report, AC evidence, remaining findings and next action.
