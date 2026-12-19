# Resume

Read when `start-run` prints `READ <skill>/reference/resume.md` or when resuming in a fresh session.

## Handoff between sessions

On `HANDOFF`, a new session or missing session ID, read `state.json`, the current slice and its dependencies’ handoffs, the matching plan rows, spec decisions and pending questions. Reconcile `next` with the branch, working tree, latest test evidence and report. Keep approved scope, mutation limits, accepted exceptions and unanswered gates. Ask only the outstanding questions. Re-run an unconfirmed check before relying on it. Keep one writer per slice even across different hosts.

## Flags first, before any work

- `BRANCH RED` → ask the user to switch, or to make the current branch the new `state.branch`.
- `FINGERPRINT FAIL` → a local snapshot or mockup changed: explain it before continuing. It complements the remote source check, never replaces it.
- `COMMITS STALE` (a squash or rebase replaced the ticket's commits) → `<dt> set-state --set commits='[{"sha":"<HEAD sha>","date":"<its %aI author date>","note":"replaces <old sha>: <subject>"}]'` with the commits it lists on HEAD that hold this ticket's code, before anything else.
- `STATE MISMATCH` (phase spec / plan / g1, yet the ticket's commits are on origin) → a state rebuilt after delivery, unless the user started a re-delivery. Repair `commits`, `mode`, `respecFrom=done` and each approved gate with `<dt> set-state --restore-gate g1=<date> --evidence "<spec section 5 row or report line>"`; then a source change goes to respec, none → done.
- `SLICE OPEN` → when the agent can list its running sub-agents, do so first; a running one on that slice owns it until it returns. A local worker list cannot rule out another host. If ownership remains unclear, ask whether another session is working on it.
- `COMPANION MISSING`, `UNVERIFIED` or `DRIFT` at point of use → [resolution failures](companion-skills.md#resolution-failures).

## Then by phase

| Phase | Resume |
| --- | --- |
| `respec` | Continue `phases/respec.md` from `next`; GΔ asked but unanswered → present it again from spec section 7 and the impact map. |
| `blocked` | Re-run each blocker's `recheck`. Resolve a fixed item with `<dt> transition-state --resolve-blocker <AC>`. Use `--to blocked` while another blocker still requires a stop, otherwise use the resolved item's `resumePhase`. Keep open items approved for `continue` in state. Report unresolved waits and stop. |
| `g1` | Rebuild the summary from the plan and decisions. Ask only unresolved points and request approval if pending. |
| `review` | Follow `next`. After edits, refresh [verification](verification.md#read-the-result) before presenting G2. |
| `g2` | Before repeating G2 for a ticket with slices, run `<dt> check-verification --key <KEY>`. If stale, missing or incomplete, reopen code per [phase 5 step 7](../phases/5-review.md) and reverify. Record `userRequested` only for actual user requests. Otherwise restore the summary and outstanding decisions. |
| `ship` | Check commit history before retrying a write. If no ticket commit exists, follow [pre-commit checks](../phases/6-ship.md). If already committed, reconcile `state.commits` and continue from the first unfinished action. |
| `done` | The first item below that fits. |

At `phase = done`:

1. `blocked` not empty → re-run each `recheck`; green → re-record that test (phase 4), update the report, fold it in per phase 7 step 4 (after the push: ask about a follow-up ticket commit).
2. `state.branch` ahead of origin → finish phase 7 from `next`.
3. The source check found a change → respec, delta loop.
4. Sources the same → report done, stop.
