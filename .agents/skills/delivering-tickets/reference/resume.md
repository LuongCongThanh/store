# Resume

Read when `start-run` prints `READ <skill>/reference/resume.md` or when resuming in a fresh session.

## Handoff between sessions

On `HANDOFF`, a new session or missing session ID, read `state.json`, the current slice and its dependencies’ handoffs, the matching plan rows, spec decisions and pending questions. Reconcile `next` with the branch, working tree, latest test evidence and report. Keep approved scope, mutation limits, accepted exceptions and unanswered gates. Ask only the outstanding questions. Re-run an unconfirmed check before relying on it. Keep one writer per slice even across different hosts.

## Flags first, before any work

Restore the [delivery target](../SKILL.md#delivery-target) before acting on any flag. For `publish` or legacy `done`, apply [phase 7 routing](../phases/7-publish.md#resume) read-only first, even on branch or history errors. A completed PR containing the work ends recovery. Check source versions before further writes.

- `BRANCH RED` → switch to the verified ticket branch when clean and unambiguous. If already merged, report the PR result. Ask only when ownership or conflicting edits prevent safe recovery.
- `FINGERPRINT FAIL` → a local snapshot or mockup changed: explain it before continuing. It complements the remote source check, never replaces it.
- `COMMITS STALE` (a squash or rebase replaced the ticket's commits) → `<dt> set-state --key <KEY> --set commits='[{"sha":"<HEAD sha>","date":"<its %aI author date>","note":"replaces <old sha>: <subject>"}]'` with the commits it lists on HEAD that hold this ticket's code, before anything else.
- `STATE MISMATCH` (phase spec / plan / g1, yet the ticket's commits are on origin) → a state rebuilt after delivery, unless the user started a re-delivery. Repair `commits`, `mode`, `respecFrom=publish` and each approved gate with `<dt> set-state --key <KEY> --restore-gate g1=<date> --evidence "<spec section 5 row or report line>"`; then a source change goes to respec, none → reconcile the existing PR and CI.
- `SLICE OPEN` → when the agent can list its running sub-agents, do so first; a running one on that slice owns it until it returns. A local worker list cannot rule out another host. If ownership remains unclear, ask whether another session is working on it.
- `COMPANION MISSING`, `UNVERIFIED` or `DRIFT` at point of use → [resolution failures](companion-skills.md#resolution-failures).

## Then by phase

| Phase | Resume |
| --- | --- |
| `respec` | Continue `phases/respec.md` from `next`; apply the GΔ criteria to remaining changes. |
| `blocked` | Re-run each blocker's `recheck`. Resolve a fixed item with `<dt> transition-state --key <KEY> --resolve-blocker <AC> --to <phase> --next "<action>" --reason "<recheck result>"`. Use `--to blocked` while another blocker still requires a stop, otherwise use the resolved item's `resumePhase`. Keep open items approved for `continue` in state. Report unresolved waits and stop. |
| `g1` | Rebuild the summary from the plan and decisions. Apply SKILL.md → *Gates* to the current plan. |
| `review` | Follow `next`. After edits, refresh [verification](verification.md#read-the-result) before presenting G2. |
| `g2` | For a zero-slice bug use [short G2](../phases/5-review.md#short-g2). For other tickets follow [G2 completion](../phases/5-review.md#g2-completion). Before repeating G2 for a ticket with slices, run `<dt> check-verification --key <KEY>`. If stale, missing or incomplete, reopen code per [phase 5 step 7](../phases/5-review.md) and reverify. Record `userRequested` only for actual user requests. Otherwise restore the summary and apply SKILL.md → *Gates*. |
| `ship` | Compare HEAD to `shipBase` and entries after `shipStart`. HEAD unchanged → continue phase 6. A new matching commit → verify the diff, reconcile its entry once and resume step 5. For older states reconstruct the current attempt from the last G2 transition, author date and diff. Resolve conflicting history before writing. |
| `publish` or legacy `done` | Follow [phase 7](../phases/7-publish.md#resume) within the restored target. |
