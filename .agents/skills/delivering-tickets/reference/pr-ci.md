# PR and CI

Run provider actions only for the [PR target](../SKILL.md#delivery-target) in `publish` or legacy `done`. The main session uses the repository provider connector or authenticated CLI. Use [Gates](../SKILL.md#gates) for decisions. An explicit earlier endpoint wins.

## Reconcile

1. Before any retry, look up active **and completed** PRs by repository, ticket branch, target and ticket. Check the source commit even if the branch disappeared. If merged with this work, return its URL and result. Leave the deleted source branch absent. Resolve ambiguous ownership or a closed unmerged PR before writing.
2. Read the live branch ref and refresh the corresponding origin refs. Compare the source SHA to local HEAD. An absent upstream setting says nothing about remote existence. Equal → skip the push. A verified first push or local commits ahead → [phase 7](../phases/7-publish.md). Divergence → inspect both histories first. A previously published branch now missing needs investigation.
3. Use the matching active PR. When absent after push, record `pushed` and create one ready for review into `git.baseBranch`. Follow the project template and `pr` companion. Include the ticket, evidence, risks and verification summary. Preserve human edits. Keep private logs and credentials out. Read back the URL, source, target and SHA. Re-query before retrying a timed-out write. Keep auto-complete disabled. Apply an authorized `docs.ticketFlow` step once. Route any resulting code changes through Repair.
4. Record `pr-open` for a newly found PR. For a known PR refresh its current status directly. A prior `hold` follows the same PR across sessions in this clone. If the local record is missing, consult the user’s saved decisions and provider history.

## Record an observation

`<dt> publication --key <KEY>` reads the local record. Refresh the provider before acting. On status changes, write a sanitized UTF-8 JSON snapshot outside the working tree and run `<dt> publication --key <KEY> --snapshot <file>`. Read the result. On a revision mismatch refresh refs and provider data and reassess. The CLI validates the supplied observation against local Git refs. It performs no network requests.

Use the actual provider values in this shape. Use full commit IDs. For `pushed` omit `pr` and `base`. For a confirmed merge of the recorded PR and head use `status: "merged"` and `merged: true` even if the branch was removed. A completed PR discovered without a local record can be reported directly from the provider.

```json
{
  "status": "ready-to-merge",
  "provider": "azure-devops",
  "repository": "project/repository",
  "observedAt": "2026-12-01T00:00:00Z",
  "runs": [
    {"id": "101", "name": "build", "status": "pass"},
    {"id": "102", "name": "unit", "status": "pass"}
  ],
  "branch": "feat/PROJ-260",
  "target": "main",
  "head": "<source SHA>",
  "base": "<target SHA>",
  "pr": 31,
  "expected": ["build", "unit"],
  "checks": {"build": "pass", "unit": "pass"},
  "policies": true,
  "mergeable": true
}
```

Include provider, repository slug, observation time and sanitized run IDs when available. A ready snapshot with `runs` must cover every reported check. Compare the expected job list with live workflows and policies each time. The CLI checks supplied observations against local refs and cannot detect a job omitted from both lists.

## Monitor

- Derive `expected` from workflows, trigger filters and branch policies. Include all applicable jobs in `checks`, including optional checks. Use distinct names for matrix jobs. Check Azure DevOps builds and policies or GitHub check runs and commit statuses. Map only success to `pass`. Exclude skipped jobs only when demonstrably inapplicable.
- Record `ci-running` while work is queued, registering, running or waiting for policies. Watch or poll with backoff. Follow the latest source and target pair, including test merge commits tied to that pair. Discard superseded attempts. Stay with the run while it progresses.
- Record `ci-failed` for failures. Inspect failed, canceled, missing or stalled jobs. Retry a transient failure once when safe. Repair ticket defects. For unavailable infrastructure, missing access, absent CI or an external dependency, report the PR, SHA, affected run and concrete blocker. Keep independent work moving.
- Record `ready-to-merge` only after re-reading the PR, all applicable checks, required policies, mergeability and both SHAs together. Require an active PR, no conflicts, no unresolved material gaps and a nonempty set of passing jobs. A cached green result alone grants no authority.

## Repair

A conflict only in the retro queue keeps both sides' lines, with no Repair. For a failed hook, changed verification inputs, any other conflict resolution or CI defect, identify the affected ACs and slices. Check sources first. Use [respec](../phases/respec.md) only for changed requirements. Otherwise run from `ship`, `publish` or legacy `done`:

```text
<dt> transition-state --key <KEY> --to code --repair <ready-slice> --next "reproduce failure" --reason "<job or hook and SHA>"
```

Repeat `--repair` for each affected slice, first naming one with satisfied dependencies. If none exists, add a scoped slice and tests to the plan and state first. The command reopens the slices and clears G2 atomically. Resume phases 3–7 including regression checks, full verification, fresh evidence and both review axes. Preserve published history. Reuse the same PR and ticket retro and restart monitoring on the new head.

## Merge decision

Send the [phase 7 report](../phases/7-publish.md) and apply [Gates](../SKILL.md#gates). On decline, repeat the verified snapshot command with `--decision hold`. While `hold` is true, leave the PR open without asking again. Only a new user instruction to reconsider clears it with `--decision resume`. This does not authorize a merge.

Immediately before an authorized merge refresh the head, target, checks and policies. Use the provider's revision guard where available. A changed revision requires fresh verification and consent. Follow the project merge strategy, verify the provider result and record `merged`.
