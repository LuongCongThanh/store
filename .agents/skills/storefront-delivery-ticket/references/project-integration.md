# Project integration

Read before onboarding, updating or delivering a ticket. Repository instructions govern project behavior; upstream supplies delivery mechanics. This reference records the adaptations between them.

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
| Publication record                                 | Git metadata outside the working tree, managed by `dt publication`. The tracker `status` and `pr` fields remain the repository's record.                                             |
| Test/browser evidence                              | `evidence/<KEY>/` under configured size limits; credentials and generated runner reports stay outside committed evidence.                                                            |
| Runner state and one-file working artifacts        | `.agent-run/`, managed by the existing runner in its ignored location.                                                                                                               |

After an agreed requirement change, update the canonical source, refresh its snapshot/fingerprint and derived digest, then follow respec and fresh gates. Update the canonical report from actual results before ship. On resume, reconcile both sets of artifacts against the diff; report mismatches before dependent work. Derived files never silently change canonical requirements.

## Plan, gates and automation

Apply `plan-task` to produce the repository plan, then populate upstream slice/test tables and test design from its seams and file list. Both representations map every AC, including command-based verification for docs changes.

Interactive delivery inherits G1, GΔ and G2. Reuse explicit approval already given in this session when it covers the same proposal; record its actual source. Never fabricate gate answers. Eligible-task Git authorization covers branch, commit, push and PR; keep it apart from unresolved product or plan decisions.

**Delivery target.** An eligible ticket defaults to `pr`; record the basis in spec section 5 as the `AGENTS.md` eligible-task Git authorization. A user request for an earlier endpoint (`review`, `commit`, `push`) wins and is saved with `set-state` before the next write. `pr` ends at the merge decision: CI ready, PR link reported, then wait.

Under `AGENT_RUN`, the runner owns transitions, ticket writes, gates, retries, retro and Git. Read `AGENT_PHASE` and the actual guard configuration; perform only the assigned role. Keep one orchestrator and use its handoff procedure if blocked.

## Git and publish

Read `.claude/rules/process/git-workflow.md` and `docs/agents/git-flow.md` before Git writes. The base's ship and publish phases and `reference/pr-ci.md` run as written, with these adaptations:

| Upstream behavior                         | Storefront adaptation                                                                                                                                                                                                                                                                                         |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Integration branch                        | The ticket branch from `dev` named per `git.branchPattern`; inspect an existing branch before resuming.                                                                                                                                                                                                       |
| Phase 1 dirty tree: commit, stash or keep | Recommend keep (paths into `state.acceptedPreexisting`) or a separate worktree; a new worktree runs `corepack pnpm install --frozen-lockfile` first, since without `.husky/_` Git skips every hook. Other work stays uncommitted and unstashed unless the user asks for exactly that.                         |
| Ticket commits, including the retro fold  | `git.commitFormat` with the full ticket slug; explicit paths; Husky hooks stay enabled. No AI tool name or attribution in commits, PR title, body or comments; `scripts/git-policy.mjs` also reads a `.claude/` path as one in the commit message, PR title and body, so name such files by their role there. |
| Create the PR from the project template   | Into `dev`, ready for review, every required section of `.github/pull_request_template.md` filled, body passed with `--body-file`; name the ticket folder.                                                                                                                                                    |
| `docs.ticketFlow` step after the PR opens | Unset, because closure happens after merge. Instead, in one follow-up ticket commit: `status: review` and `pr: <number>` in the ticket, the matching index row. Push it, then monitor.                                                                                                                        |
| Merge decision                            | Ask once when ready. Merge needs green CI and the user's instruction after reviewing that PR; squash into `dev`, never `main`. PR creation or G2 approval grants no merge.                                                                                                                                    |
| After merge                               | Close per [the tracker](../../../../docs/agents/issue-tracker.md#đóng-ticket-sau-khi-merge): a separate small docs PR sets `done`, moves the folder and updates the index.                                                                                                                                    |

The runner never merges. `.prettierignore` identifies workspace-synced files: hook and shared-rule changes belong at their owning source and follow the existing sync workflow.

## Update

`--update`, or a newer upstream release to adopt. ADR 0002 keeps `.agents/skills/delivering-tickets` byte-identical to the pinned upstream source; upstream ADR 0010 pins releases, never `main`.

1. Choose a release tag of `LuongCongThanh/delivery-ticket` newer than `ref` for `delivering-tickets` in `skills-lock.json`. No tag for the wanted version → stop and ask the user to release one.
2. Work on a branch from `dev`. Replace the folder with exactly the tag's tree: install through the skills CLI, or extract `git archive <tag>` from an upstream clone. Its entries in `.claude/skills/` and `.github/skills/` are symlinks, written as text files where a checkout cannot create symlinks; this overlay reads the base by its `.agents/skills/` path, so it works where a checkout cannot create symlinks. The folder keeps its `.prettierignore` entries and is never formatted.
3. Set `commit` (the tag's commit), `ref` and `computedHash` in `skills-lock.json`. Compute the hash with the lock v2 algorithm described in [task 31's report](../../../../docs/supporting/plan/tasks/done/31-skills-lock-integrity/report.md#cách-tính-hash-lock-version-2); confirm the algorithm first by reproducing the old hash on the old folder.
4. Read the upstream `CHANGELOG.md` entries between the two versions and the changed phase/reference files. Update this overlay where it duplicates or contradicts them (bump its `version` and add a `CHANGELOG.md` entry), and the version line in `docs/supporting/delivery/onboarding.md`.
5. Run `dt onboard --verify` with the new `dt` and `DT_SKILL_ROOT` at the updated folder, then `pnpm format:check`, `pnpm docs:check`, `pnpm lint:tooling` and `pnpm test:tooling`. Report results; commit and PR only when the user asks.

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
