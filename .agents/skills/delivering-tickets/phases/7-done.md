# Phase 7 — done, retro note, push

1. **Report.** Finalised and committed in phase 6. Something must change (an external request got answered) → edit it; step 3 folds it in.
2. **Retro note.** Sources: this session; after a cleared context, `state.json`, the report and `.delivery/<key>/logs/`. Append 3–5 lines for this ticket to `.delivery/retro-queue.md` (config `paths.retroQueue`):

   ```
   ## <KEY> (<yyyy-mm-dd>, <mode>, <n> slices)
   - <what cost a retry, a user correction, a guard block, a debug loop or an expensive call — and its cause>
   - <the shortest fix that would have prevented it, if known>
   ```

   Write nothing else now: no gotcha, no rule, no skill edit. Exception: a user correction of *how to work* goes to the agent's memory when the agent has one.
3. **Retro due?** Count the `## ` entries in the retro queue. Count ≥ config `retro.every` (default 7) → after the push, tell the user a retro is due and run `reference/retro.md` when they agree (a gate of its own).
4. **Fold and push.** `<dt> set-state --set next="delivered"`: the last state write, so the pushed commit holds `phase: done`. Stage `.delivery/<key>/state.json`, the retro queue, any report edit and the docs and snapshots of a respec without code by explicit path, `<dt> check-staged --key <KEY>`, then commit per `state.pushMode`: `one-commit` and still unpushed → `git commit --amend --no-edit` (hooks run again); otherwise a new ticket commit `add retro note`. Then:

   ```bash
   <dt> check-ship --key <KEY>
   ```

   `SHIP OK` → `git push origin <branch>` (and the PR step of phase 6 when `git.flow` is `pr`). The sha in `state.commits` stays as recorded; `dt` follows it through the amend by its author date. A `FAIL commits` line → show the user the listed commits and push only after they decide. Push rejected → take in the remote branch the way config `git.pushRejected` says: `merge` (default) → `git pull --no-rebase origin <branch>`; `rebase` → `git fetch origin` then `git rebase origin/<branch>`. Conflicts → resolve hunk by hunk by the intent of each side, keep both behaviours unless they contradict, ask the user when they do; finish the merge or rebase, run the slice check on the conflicted files, push.
5. **Tell the user:** branch, commit sha (`git rev-parse HEAD`), report path, evidence index path, per-AC result, open external requests, shared-environment data created, retro due or not. State plainly what was not verified.

## Done when

- The retro note is in the queue and committed; `git status --porcelain` lists nothing of this ticket.
- `state.branch` is not ahead of its origin, and the ticket reached origin (as one commit, or as its commits with `each`).
- The final message covers every item of step 5.
