# state.json

`.delivery/<key>/state.json`, committed with the ticket (ADR 0005). Created in phase 1; updated at the end of every phase, slice and gate through `set-state` and `transition-state`. Never holds a token, password or secret.

```json
{
  "key": "PROJ-260", "url": "...", "title": "<ticket title>", "type": "story",
  "branch": "feat/PROJ-260-audit-dashboard", "phase": "code", "mode": "full",
  "gates": { "g1": "2026-10-02", "g2": null },
  "bug": null,
  "slices": [
    { "id": "S1", "acs": ["AC01", "AC02"], "dependsOn": [], "status": "done",
      "handoff": { "exports": ["CurrencyFilter props: options, value, onChange"], "decisions": ["filter shared by 3 screens"], "forNext": ["S2 reuses CurrencyFilter"] } },
    { "id": "S2", "acs": ["AC04"], "dependsOn": ["S1"], "status": "code", "startedAt": "2026-10-03T08:00:00Z" }
  ],
  "currentSlice": "S2",
  "next": "S2: write BalanceSummary test for AC04, then implement",
  "approvedMutations": ["create order for account demo-1"],
  "devRecords": [{ "id": "ORD-8", "date": "2026-09-28", "state": "Completed", "note": "happy case" }],
  "blocked": [{
    "ac": "AC02", "summary": "export returns 404 on empty list", "since": "2026-10-02",
    "request": "docs/tickets/PROJ-260/PROJ-260-report.md#3-external-requests",
    "recheck": "<one command whose exit 0 means fixed>",
    "decision": "continue", "resumePhase": "test-real"
  }],
  "sources": {
    "ticket": { "kind": "jira", "ref": "PROJ-260", "version": "2026-10-01T09:12:00Z", "snapshot": ".delivery/proj-260/sources/ticket-20261001.md", "subtasks": { "PROJ-376": "2026-10-01T08:00:00Z" } },
    "spec": { "kind": "confluence", "ref": "123456", "version": 7, "snapshot": ".delivery/proj-260/sources/spec-v7.md" },
    "apiContract": null
  },
  "sinceRef": null, "respecFrom": null, "delta": null,
  "userRequested": [{ "date": "2026-10-03", "request": "rename column header X", "files": ["src/..."] }],
  "acceptedPreexisting": [],
  "acceptedRedTests": [{ "id": "TC-ORD-006", "reason": "red 2/3 on HEAD", "since": "2026-10-19" }],
  "notes": { "Q3": "contract has no rateDate; the endpoint on staging returns it" },
  "commits": [], "deliveryTarget": "pr", "pushMode": "one-commit",
  "sessions": [], "transitions": [], "lastTransition": null
}
```

## Fields

- `type`: `story | bug`. `bug` (bug only): `{ "origins": [...], "redCommand", "rootCause": "<file:line — mechanism — probe>", "seam", "debugTags": [...] }`.
- `shipStart` and `shipBase` are owned by `transition-state`. At G2 → ship they capture the prior commit count and HEAD. Append the current commit exactly once. Earlier commits belong to prior cycles.
- `publish` is the final tracked phase. Legacy `done` uses the same recovery procedure. [Provider observations and merge holds](pr-ci.md#record-an-observation) are stored separately in the repository’s Git common directory under `dt-publication`. They are shared across local worktrees, not across clones.
- `retroFile`: this ticket's [ticket retro](../phases/7-publish.md#ticket-retro), a `.md` file under `<paths.retro>/tickets/`; a batch's files share one folder. Unset until a batch, G2 at target review or phase 7 sets it.
- `deliveryTarget` sets the [last authorized action](../SKILL.md#delivery-target). Restore legacy limits before writes. `pushMode` controls timing within that limit.
- `branch`: the integration branch. `pushMode`: `one-commit | each`, set at G1; unset reads as `one-commit`.
- `phase`: `spec | plan | g1 | code | test-real | verify | review | g2 | ship | publish | done | respec | blocked`. `test-real` only with capability `real-api`.
- During `phase: "spec"` the state may lack `branch`, `next` and `mode`; from `plan` onward all three are required.
- `slices[]`: ids unique, every `dependsOn` exists, no cycles; `status` `todo → code → done`; `startedAt` written with `code`. `handoff` ≤ 5 lines, only what later slices reuse; a work log belongs nowhere.
- `sources.<name>`: `{ kind, ref, version, snapshot }`. `kind` ∈ `jira | github | markdown | confluence | notion | google-docs | url | openapi | file`; `version` is what the source reports (timestamp, version number, or the content sha256 for a file / markdown ticket). `apiContract` (capability `api-contract`) adds `pattern` and `scopedSha256`. `null` = not used.
- `source-fingerprints.json` (next to the state): sha256 of every snapshot and mockup file; `<dt> check-source-fingerprint --key <KEY> --check` detects local changes, `--update` runs only after phase 1 or respec saves an accepted version.
- `delta` (respec only, until its commit): `{ acs, files, tests, tcs, base }`.
- `blocked[]`: `ac`, `summary`, `since`, `request`, `recheck` (exit 0 = fixed), `decision` (`wait | continue | wip-commit`), `resumePhase` (`spec | plan | code | test-real | verify | review`). `check-state` rejects an incomplete item.
- `approvedMutations` / `devRecords` (capability `real-api`): writes approved at G1 / writes made.
- `approvedLargeFiles`: paths over `evidence.maxFileMB` the user agreed to commit; `check-staged` passes them.
- The main session records `gates` under SKILL.md → *Gates*. Other user-owned fields require the corresponding user decision.
- `gates.g2` is cleared when the ticket enters `g2`, or leaves `respec` for work on the code: recheck the new diff against the authorization.
- `acceptedPreexisting`: files of other work, never staged; an entry ending in `/` keeps a whole folder.
- `notes`: the reasoning behind each spec section 5 answer, keyed by its id, read only when the answer is challenged; and what a sub-agent found for an open *needs user* item, keyed by AC or test id.
- `next`: the one concrete next action, rewritten after every step.
- `commits[]`: `{ sha, date, note? }`; `date` is the full author date (`git log -1 --format=%aI`), `note` records a WIP commit or a hook bypass the user ran. An amend or rebase changes the sha and keeps the date, as long as the subject names the key, or the id a slug key starts with (`#107`, `(107)` for `107-shared-store`, per `git.keyPattern`): `start-run` then prints `COMMIT MOVED <old> -> <new>`; use `<new>` in git commands and leave the entry.
- `sessions[]`: `{ id, agent, since }`, keyed by agent and ID. The most recently active session is last. `start-run` and `transition-state` maintain this list. `transitions[]` and `lastTransition`: appended by `transition-state`. Never edit them by hand.

## Concurrent updates

On `State conflict`, re-read the ticket and check whether the intended change still applies before retrying. The three state writers hold `state.json.lock` during comparison and replacement. After an interrupted write, confirm the PID recorded in the lock has exited and no other session is writing before removing a stale lock. Keep `state.json` as the last committed write. Exclude leftover temporary files and locks from staging.

## Delivery metrics

The main session records measured values via `<dt> set-state --key <KEY> --set deliveryMetrics.workers=2`, replacing the sample value. Keep cumulative counts across sessions. Omit unknown values. Track `workers` (distinct delegated workers), `unnecessaryDelegations` (reviewed against delegation criteria), `reviewFindings`, `fixRounds`, `firstPass` (boolean, first full verify passed) and `tokens` only when the host supplies the complete count.

`<dt> metrics --key <KEY>` or `<dt> metrics --last 10` prints one JSON row per ticket. Recent means state file modification time. Phase seconds cover adjacent transitions, including waits. Observed seconds span first to last transition. The pass rate uses the latest full verification record, excluding optional skips. A missing measurement stays null. Inspect freshness with `<dt> check-verification --key <KEY>` before using that record to approve work.
