# Phase 6 — commit to the integration branch

Only after G2 closes. Read the project gotchas about hooks and git, if any.

**Git.** The skill commits only to the integration branch (`state.branch`), with the subject format of config `git.commitFormat` (default `<KEY>: <imperative description>`). Two push modes, stored in `state.pushMode` at G1:

- **`one-commit`** (default): phase 7 amends only the current unpublished ticket commit before push.
- **`each`**: push every ticket commit right after it is created; later changes are new ticket commits, pushed the same way.

Apply [delivery target](../SKILL.md#delivery-target) first. Both push modes require a push-capable target.

A guard bypass is a command the user runs, never the agent.

0. The move to ship checked verification, trace and report. On a resume, or after any later edit, run `<dt> check-verification --key <KEY>`; a stale or incomplete result → [Repair](../reference/pr-ci.md#repair). **Source check** (SKILL.md → *Source check*). A change since G2 → respec.
1. **State and branch.** `<dt> check-state --key <KEY> --expect-phase ship` is green and `git branch --show-current` is `state.branch`; otherwise stop and fix the state or ask about the branch.
2. **Finalise the report** before staging (later changes reach it only by amending in phase 7): summary, per-AC results, evidence, open external requests, shared-environment data left behind (`state.devRecords`). The sha lives in `state.commits`, not the report. Changed the report or plan here → `<dt> check-report --key <KEY>` and `<dt> check-ac-trace --key <KEY>`.
3. **Stage** the ticket's code, tests, E2E files, visual baselines, locale files, the docs `docs/tickets/<KEY>/`, the state `.delivery/<key>/` and the evidence `evidence/<KEY>/`, by explicit path:

   ```bash
   git add -- <explicit paths>
   <dt> check-staged --key <KEY>
   ```

   It fails while a secret (`.env*`, auth storage, a token-shaped string in `.delivery/` or `evidence/`), a generated report folder from config `guards.generatedPaths`, or a file over `evidence.maxFileMB` not approved at G2 is staged; unstage it before going on.
4. **Commit** with the message from `templates/commit-msg.md`: `git commit -F .delivery/<key>/commit-msg.txt` (a long pre-commit hook → run it in the background when the agent can, and wait). Inspect the actual committed diff after successful hooks. For a failed hook:
   - for code, test or configuration changes, including hook edits, preserve the diff and enter [Repair](../reference/pr-ci.md#repair) before retrying. For a message-only failure correct the message and rerun staging checks. Retry only after the checks pass.
   - only on files outside the ticket (the case G2 decided) → the bypass is the user's own command: print it alone in a fenced block and wait until the user has run it; record `"note": "hook bypassed by the user: <reason>"` on that commit.
5. Verify the commit at HEAD on `state.branch` against the reviewed diff and `shipBase`. Append its full SHA and author date (`git log -1 --format=%aI`) to `state.commits` once, in the same call: `<dt> transition-state --key <KEY> --to publish --push 'commits={"sha":"<sha>","date":"<date>"}' --next "finish saved delivery target" --reason "current ticket commit created"`. A stale verification result requires [Repair](../reference/pr-ci.md#repair). Follow phase 7 for both push modes.

## Done when

- The current ticket commit contains only checked paths, the final report and evidence.
- Its SHA is recorded after the `shipStart` offset and `phase` is `publish`.
