# Phase 7 — publish

## Resume

Restore the [delivery target](../SKILL.md#delivery-target) before recovery or writes. For legacy `done` use this same routing.

- `review` → report the current state and stop.
- `commit` → verify local HEAD and the reviewed diff. Use steps 1–3 locally, then report. Amend only a proven unpublished commit.
- `push` → check origin refs and history, including a missing previously published branch. Stop for investigation before recreating a deleted branch. Use steps 1–4 and report the confirmed SHA.
- `pr` → [Reconcile](../reference/pr-ci.md#reconcile) steps 1–2 read-only first. A completed PR containing the work ends recovery. Otherwise continue through step 6.

Resume at the first incomplete action. Recheck open AC blockers and source versions before further commits. Changed sources follow [respec](respec.md). When the final commit already reached its target with no local work left, skip completed steps including the retro entry.

## Steps

1. Confirm the reviewed ticket commit and report. For a push-capable target with `pushMode = each`, send the outstanding ticket commit using step 4 before folding the state. Check whether origin already contains it first.
2. Append one entry per ticket to `paths.retroQueue` (default `.delivery/retro-queue.md`). Reuse it on retries and subsequent fixes. Record a concrete cause of rework and a possible prevention in 3–5 lines beneath `## <KEY> (<yyyy-mm-dd>, <mode>, <n> slices)`. If the queue count reaches `retro.every`, mention it in the report. Run retro only on request.
3. Fold the tracked `publish` state, retro entry, any updated report and source snapshots into the ticket. Stage only the intended paths. Inspect the full index and run `<dt> check-staged --key <KEY>`. If nothing remains, skip the commit. For `one-commit` amend only the verified current ticket commit while unpublished (`git commit --amend --no-edit`). Otherwise make a follow-up ticket commit. Leave the recorded SHA and author date intact for amend reconciliation. Hook failures follow [phase 6](6-ship.md). Verify the actual diff after hooks. Any code, test or configuration change requires [Repair](../reference/pr-ci.md#repair) before push.
4. Before each push, check the branch, source versions, diff and `<dt> check-ship --key <KEY> --before-push`. Require `SHIP OK` and account for every uncommitted path. Push only the verified ticket branch with `git push origin <branch>`. Confirm the remote SHA. On rejection refresh the remote and inspect incoming commits. For a compatible non-fast-forward apply `git.pushRejected` (merge or rebase) to unpublished work only. Recheck any changed inputs through Repair and repeat step 4. For access errors, unrelated commits or contradictory intent apply SKILL.md → *Gates*.
5. For `pr` only, complete [PR and CI](../reference/pr-ci.md) from the verified remote head.
6. Report branch, SHA, PR URL, CI results, report and evidence paths, per-AC outcomes, open external requests, data created on shared environments, unverified items and any retro due. For PR delivery apply the [merge decision](../reference/pr-ci.md#merge-decision) once.

## Done when

- No uncommitted ticket changes remain and HEAD matches the reviewed local result. For push and PR targets, confirm the final SHA on origin.
- For PR delivery, the provider confirms the revision is ready for merge or already merged. A user hold leaves the PR open. Report blocked or pending work as such.
