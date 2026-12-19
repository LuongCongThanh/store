# Project integration

Read before onboarding or delivering a ticket. Repository instructions govern project behavior; upstream supplies delivery mechanics. This reference records adaptations between them.

## Tracker and artifacts

`docs/agents/issue-tracker.md` owns status, dependencies, artifact locations, report headings and closure. `docs/supporting/plan/README.md` is navigation. Resolve folder tickets (`NN-slug/spec.md`) and existing one-file tickets (`NN-slug.md`) without migrating them during delivery.

The upstream CLI requires numbered template sections and `<KEY>-spec.md`, `<KEY>-plan.md`, `<KEY>-report.md`; it cannot parse the repository's canonical layout directly. Keep `paths.tickets` separate from the tracker:

| Artifact                                           | Owner and write rule                                                                                                                                                                 |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Local ticket requirements, status and decisions    | Canonical tracker. Agreed requirement changes go here first; clarification preserves status. New tickets use `todo`.                                                                 |
| Repository plan                                    | `plan-task` output at the location the tracker/runner specifies, including lite mode.                                                                                                |
| Repository report and metric                       | Tracker format and measured results. Link detailed evidence instead of copying logs.                                                                                                 |
| CLI spec/plan/report in `.delivery/tickets/<KEY>/` | Derived check inputs using upstream templates. Include canonical source path and AC mapping. Preserve AC wording; owner classification, TC IDs and test tables add execution detail. |
| CLI state, snapshots, test design and verification | `.delivery/<key>/`, managed by upstream commands. Commit sanitized artifacts; they do not own tracker status.                                                                        |
| Test/browser evidence                              | `evidence/<KEY>/` under configured size limits; credentials and generated runner reports stay outside committed evidence.                                                            |
| Runner state and one-file working artifacts        | `.agent-run/`, managed by the existing runner in its ignored location.                                                                                                               |

After an agreed requirement change, update the canonical source, refresh its snapshot/fingerprint and derived digest, then follow respec and fresh gates. Update the canonical report from actual results before ship. On resume, reconcile both sets of artifacts against the diff; report mismatches before dependent work. Derived files never silently change canonical requirements.

## Plan, gates and automation

Apply `plan-task` to produce the repository plan, then populate upstream slice/test tables and test design from its seams and file list. Both representations map every AC, including command-based verification for docs changes.

Interactive delivery inherits G1, GΔ and G2. Reuse explicit approval already given in this session when it covers the same proposal; record its actual source. Never fabricate gate answers. Eligible-task Git authorization already covers branch, commit, push and PR; distinguish it from unresolved product or plan decisions.

Under `AGENT_RUN`, the runner owns transitions, ticket writes, gates, retries, retro and Git. Read `AGENT_PHASE` and the actual guard configuration; perform only the assigned role. Keep one orchestrator and use its handoff procedure if blocked.

## Git and completion

Read `.claude/rules/process/git-workflow.md` and `docs/agents/git-flow.md` before Git writes.

| Upstream behavior                 | Storefront adaptation                                                                                                                            |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Ask for an integration branch     | Use the ticket branch from `dev` under repository branch rules; inspect an existing branch before resuming.                                      |
| Clean or accept a dirty checkout  | Preserve unrelated files, inspect overlaps and isolate eligible work per repo policy. Record pre-existing paths; never auto-stash or reset them. |
| Default commit and push-only flow | Use the configured Conventional Commit format for every ticket commit, including retro. Stage explicit paths and keep hooks enabled.             |
| Close in the delivery PR          | Open a PR into `dev` with the current template and verified review result. Close the ticket in a separate docs PR after merge.                   |
| Amend final report/retro          | Amend only with session authorization; otherwise use an authorized corrective commit. Preserve other authors' commits.                           |
| Update source in place            | ADR 0002: update through skills CLI, inspect changes, refresh pin/lock/mirrors and verify the overlay against the new version.                   |

Keep the full ticket slug in each subject (e.g. `fix: 42-cart-total preserve the rounded subtotal`). If a rebase or amend changes a SHA, `dt check-ship` uses the slug and author date to identify the commit. After rewriting history, run `dt check-ship` before adding a separate retro commit. If two candidates share the same slug and author timestamp, verify their diffs and reconcile the recorded SHA through `dt set-state` only when the match is unique. Otherwise report the ambiguity and stop before pushing.

CLI phase `done` starts phase 7. In the default `one-commit` mode the commit can still be local. On entry or resume, check the saved action, local HEAD, remote branch tip and existing PR (including merged PRs) before acting.

1. If the PR already merged, verify the merge and follow the tracker's closure procedure. If it closed without merging, report that decision before reopening.
2. Otherwise finish pending phase 7 steps, including retro and ship checks. Push missing commits, then verify the remote tip matches local HEAD. If remote status is unavailable or diverges, resolve that before reporting success.
3. Reuse the existing PR or open one if missing. Confirm its head, base and open state before setting `review` and `pr`. Update the tracker index in the same change, push the metadata update and verify the final PR head. Keep `review` until merge.

Eligible task work has Git permissions from `AGENTS.md`; outside a task, Git writes require a user request. Merge needs green CI and the user's instruction after reviewing that PR. PR creation or G2 approval does not authorize merge. The runner does not merge.

Apply repository attribution policy to commits, PRs and review comments. `.prettierignore` identifies workspace-synced files; hook/shared-rule changes belong at their owning source and follow the existing sync workflow.

## Onboarding

Start from `../delivery.config.example.json`; resolve paths from the repository root and select actual hosts. Compare upstream guards with project hooks before writing config. Keep Husky and provider settings; `guards.gitHooks: []` delegates to existing hooks. Preserve secret and `.agent-stop` protection.

The seed proposes project boundaries and Vitest related tests. Browser tests stay scoped to changed flows/specs. Decide other capabilities from evidence:

- **i18n:** namespaces are split across `src/lang/vi/` and `src/lang/en/`. Upstream's flat comparison would compare unrelated namespaces. Select a namespace-aware check before enabling; both languages remain required.
- **API contract:** generated TypeScript is not JSON accepted by `check-contract`. Confirm a pinned JSON source through the integration workflow before enabling; generated output remains generated.
- **visual / a11y / design-assets / evidence-media:** inspect installed tools and approved design sources. Screenshots alone do not prove visual comparison or axe checks.
- **real-api:** off until environment, owned accounts, data and writes are explicitly settled. Static `api-security-review` remains read-only and grants no service calls or scanners.
- **scoped-typecheck:** retain full required project typecheck.
- **companions:** resolve at point of use against upstream's lock. Preserve project skills; resolve drift through isolated pinned companions rather than overwriting them.

Derive current commands and scope from `package.json` and `CONTRIBUTING.md`. Preview `verification-plan`; required `NOT_RUN` checks remain unresolved. Schema validity of the seed is not completed onboarding or a passing ticket gate. Onboarding may refine the seed; installation alone does not activate it.
