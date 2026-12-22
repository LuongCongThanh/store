# Respec — a ticket source changed

Entered when the source check (SKILL.md → *Source check*) finds a newer version of a `state.sources` entry. Goal: work only on what changed, with the impact resolved under SKILL.md → *Gates*, and never keep building on an outdated AC.

`state.respecFrom` holds the interrupted phase. `state.sources` moves to the new versions only at step 9, so every run until then finds the change again and resumes here.

## Steps

1. **Fetch the new version** of each changed source (`reference/source-check.md` → *Sources*) into `.delivery/<key>/sources/<source>-<new version>.md`, next to the old snapshot (`state.sources.<source>.snapshot`), which stays. An API contract: run `<dt> check-contract --key <KEY>` without `--accept`; the fields it lists are the diff of step 2.
2. **Diff** old snapshot vs new: `git diff --no-index --word-diff <old snapshot> <new file> > .delivery/<key>/logs/respec-<source>.diff`, then read the diff. Structured fields (AC list, sub-tasks, links): compare directly. No old snapshot → the source's own history, or ask the user for the old version; never guess the delta.
3. **Classify each AC:** `added` / `changed` / `removed` / `unchanged`. Wording-only edits that keep the behaviour → `unchanged`, quoted in the change log. A changed AC may also change its owner.
4. **Impact map** for every non-`unchanged` AC, from the plan's test and slice tables (lite: spec section 6): code files and tests tied to the AC; slices containing it; section 5 decisions the new text contradicts; shared-environment writes not yet approved; external dependencies → request if not ready; evidence whose test, code or screen moves → `delta.tcs` (a `removed` AC's evidence goes at the next collect).
5. **Update the spec.** Over 7.5 KB → first merge superseded section 5 rows and older section 7 rows into one line each. AC table and API table to the new version; header version; one section 7 row per change. Contradicted section 5 decisions → mark `superseded by <version>`, keep the row. Update the plan (or spec section 6) for the affected ACs only.
6. **Choose the gate.** If `respecFrom` is `spec`, `plan` or `g1`, finish any missing spec rows and route the revised plan to G1. Skip step 7, leave `delta` null and continue at step 8. For a blocked ticket use the affected blocker’s `resumePhase` to select the branch. If several blockers point to different phases, resolve the active blocker first.

   **Gate GΔ after G1** (SKILL.md → *Gates*): change log per AC, impact map, slices / phases that reopen, new writes, external requests, and new open questions (`grilling` only for real gaps). Apply the GΔ criteria before changing code.
7. **Delta scope.** When GΔ closes, write `state.delta`: `{ "acs", "files", "tests", "tcs", "base" }` from the impact map. `base` = the last ticket commit after ship, else a tree of the work tree taken now:

   Create a temporary Git index outside the working tree. Set `GIT_INDEX_FILE` to its absolute, initially unused path for these commands only. Initialize it with `git read-tree HEAD` (or `git read-tree --empty` for an unborn branch). Stage only the reviewed ticket paths with `git --literal-pathspecs add -A -- <paths>`, including new files and tracked deletions. Use the tree ID from `git write-tree` as `base`. On success or failure restore the previous environment and remove only this temporary index. Verify the real staging area is unchanged before continuing.

   Limit edits to `state.delta`. Full verification still covers the ticket.
8. **Reopen** per `state.respecFrom`. For ship, only commits after `shipStart` count. Apply unchanged rows first.

   | Interrupted at | Then |
   | --- | --- |
   | spec / plan / g1 | return to `plan` to finish the plan with the new ACs and present G1 |
   | blocked | the row of the blockers' `resumePhase`; store it as `respecFrom` |
   | code | slices with a changed / removed AC → `status: "todo"` (done ones too); a new slice for added ACs; continue phase 3 |
   | test-real / verify / review / g2, or ship with no ticket commit | as for code, then the later phases on the delta |
   | ship with no commit, every AC `unchanged` | docs only (section 7), staged with the ticket commit; `respec → ship` |
   | ship with a commit, every AC `unchanged` | docs only; `respec → publish` with an empty delta, and phase 7 commits them |
   | ship with a commit, publish or legacy done | **delta loop**: new slices for the changed ACs, phases 3 → 7 on the delta, a second ticket commit (`update for <source> <new version>`), approved at G2 |
   | publish or legacy done, every AC `unchanged` | docs only, return to the saved phase with an empty delta |

   | Phase | On the delta |
   | --- | --- |
   | 3 code | slice check with `--files <delta.files>`, final check too |
   | test-real | only `delta.tcs` |
   | 4 verify | run full verify without `--files`, refresh evidence for `delta.tcs` and delete removed ACs’ evidence |
   | 5 review | `code-review` on `git diff <delta.base> -- <delta.files>`; spec = the changed AC rows and their section 7 rows |
   | 6 ship | stage the delta files and docs |

9. Move `state.sources` to the new versions: a linked document with `<dt> save-snapshot --key <KEY> --name <source> --from <new file> --version <new version>`, the contract with `<dt> check-contract --key <KEY> --accept`, the ticket with `set-state` (`version`, `snapshot`). Then run `<dt> check-source-fingerprint --key <KEY> --update`, transition from `respec` to the target with the table outcome as `--reason`, then clear `respecFrom`. Re-evaluate G2 when reopening implementation. `transition-state` clears `delta` at `ship → publish`.

## Test rules for a changed AC

- Change the test to the new AC text **first**, see it fail, then change the code.
- Removed AC → delete its tests and the code that only served it (check nothing else uses it).
- Weaken or delete an assertion only when a new AC line requires it; quote that line in the report.
- `check-ac-trace` passes again (in the delta loop it also searches the commits in `state.commits`; do not pass `--since`).

## Done when

- Every non-`unchanged` AC has an impact row and a section 7 row.
- Before G1, the revised plan is queued with `delta` null. After G1, GΔ is answered and `state.delta` holds the impact map.
- `state.sources` holds the new versions.
