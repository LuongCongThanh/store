# Phase 5 — two-axis review + fix loop

Goal: the code **and the tests** are right and follow the ACs. For a zero-slice bug at G2, use [short G2](#short-g2).

1. **Mechanical checks first** (cheaper than a reviewer, and the reviewer gets their output):

   ```bash
   <dt> check-state --key <KEY>
   <dt> check-test-design --key <KEY>
   <dt> check-ac-trace --key <KEY>
   <dt> check-scope --key <KEY>
   ```

   Plus the review-time check of every enabled capability that has one (`boundaries`, `i18n`; `reference/capabilities.md`). A failure → fix it before the review (missing test → write it; TC id typo → fix plan or title; unplanned file → add it to the plan if an AC needs it, else revert; doc over its size cap → cut repetition).
2. **Diff.** `<base>` = `HEAD`, or `<first sha in state.commits>~1` when ticket code is already committed. Run `git add -N -- <new ticket files>` so untracked files appear. Each axis gets only the part it judges:

   ```bash
   # Standards: code and tests the ticket wrote (no ticket docs, evidence, state, snapshots, ticket retros)
   git diff <base> -U1 -- . ':!evidence' ':!.delivery' ':!docs/tickets' ':!<config paths.retro>/tickets' <config review.excludeStandards> > .delivery/<key>/logs/review-standards.diff
   # Spec: production diff and a test index for locating assertions
   git diff <base> -- <config review.sourcePaths> <config review.excludeTests> > .delivery/<key>/logs/review-spec.diff
   <dt> test-titles --base <base> > .delivery/<key>/logs/review-test-titles.txt
   ```

   Confirm the Standards diff covers the ticket files. For a test-only ticket, Spec uses the Standards diff and test index to locate assertions. Otherwise confirm the Spec diff includes the affected production code. Respec: `<base>` = `delta.base`, paths = `delta.files`.
3. **Review.** Apply the `code-review` companion in every mode. Use its Standards and Spec criteria with the following execution order, which overrides its parallelism requirement. Prefer two fresh parallel workers (`parallel`), then two fresh workers in sequence (`sequential`), then two separate main-session passes (`main`). Save Standards before starting Spec in sequential or main mode. Keep each axis on its assigned inputs. Record the actual mode in the report and disclose shared context in main mode. Give it, so it does not look for an issue tracker:
   - fixed point `<base>` and the diff files of step 2 instead of its own diff: Standards reads `review-standards.diff`, Spec reads `review-spec.diff` and uses `review-test-titles.txt` to open each mapped test body and its assertion helpers;
   - spec: `docs/tickets/<KEY>/<KEY>-spec.md` (+ plan when full, + API contract) and `state.userRequested` (in scope, not creep);
   - standards sources: the files in config `docs.standards` and `docs.testing`;
   - extra brief for **Spec**: "For every AC, cite the assertion file:line, expected outcome and how the test observes it. A title alone provides no proof. Mark unreadable or missing assertions unverified. Flag ACs or branches with no test, tests that only assert a mock was called or an element exists instead of the AC's result, and visual baselines that contradict the AC." Attach the `check-ac-trace` output;
   - extra brief for **Standards**: "Test files are in scope; judge them against the project's test docs.";
   - both reports in the config's `language`, under 600 words (lite: 400), each finding with file:line and the quoted standard or AC line.

   The main session saves each report to `.delivery/<key>/logs/review-standards.md` / `review-spec.md`.
4. **Verify** findings that would change code: open the cited lines yourself before acting; reviewers can be wrong.
5. **Fix loop: stick to the ACs, at most 2 rounds.** No finding changes code → no rounds. Round 1 applies every verified `fix` / `revert` in one pass, then runs the round check once; round 2 handles only what round 1 left red or broke. After round 2 report remaining findings. Correctness failures keep G2 open. Record non-blocking dispositions and escalate unresolved decisions under Gates. Write each round's notes in the plan and report as short as their size caps allow when you write them: a cap found red at G2 costs one more round.
   - fix: hard standard violations in the diff; implementation that contradicts an AC or the contract; missing or weak tests for an AC.
   - revert: scope creep the agent added on its own (no AC, no user request), unless a project rule forces it on a line the ticket changed.
   - report only: smells, pre-existing issues, points for the product owner or another team. Ask before reverting anything in `state.userRequested`.
   - each fix: regression test first when there is a seam.
   - round check, once per round: `<dt> slice-gate --key <KEY> --label review-r<n> --trace [--specs <the ticket's E2E specs>]`, with every changed spec the plan names (phase 4 step 1); changed UI → re-record its evidence (phase 4 steps 2–3).
6. **Verify the final changes.** After fixes, repeat [phase 4](4-verify.md) checks and evidence collection while staying in review. Recheck affected assertions and findings against the updated diff. Run `<dt> check-verification --key <KEY>` and resolve [stale or missing evidence](../reference/verification.md#freshness-and-recovery).

   **Write** the report section *Code review* from the template within the report's size cap: every *How it ran* row; Standards and Spec separate, one row per finding (id, file:line, verdict fixed / reported / reverted, short reason; smells grouped); *AC ↔ test*; *Scope*; *Requested changes*; *Review gaps*. Close every [review gap](../GLOSSARY.md) you can in scope first; list the rest with what it touches and a recommendation. Complete every other section, then `<dt> check-report --key <KEY>`; fix every failure before G2.
7. **G2** (main session, SKILL.md → *Gates*):
   1. Record observed session totals per [delivery metrics](../reference/state.md#delivery-metrics) before closing G2. `<dt> check-state --key <KEY>` again, then `<dt> check-ship --key <KEY>`. Fix in-scope issues and rerun the check. At G2, `WARN tree` is expected for planned changes. Compare the full porcelain status with scope and accepted pre-existing paths. Continue on `SHIP OK` when accounted for. Resolve unexpected paths, foreign commits and failures under SKILL.md → *Gates*.
   2. `<dt> transition-state --key <KEY> --to g2 --next "present G2" --reason "review complete"`.
   3. Present G2: unresolved risks from step 1; verification gaps and skip reasons; how the review ran and its summary; review gaps, asked per SKILL.md → *Gates* 4 with the answers recorded in section 4.6; scope (shared files, requested changes); AC ↔ test; test counts; files to eyeball; open rows of `<KEY>-gap.md` and `<KEY>-ui-gap.md`; open external requests; the commit message from `templates/commit-msg.md`. List the planned actions on `state.branch` and apply SKILL.md → *Gates*.
   4. Work added at G2 → record `userRequested` and the affected ACs, tests and files in the spec and plan. Reopen the affected slices as `todo`, or add a slice, and set `currentSlice` to the first ready one. Reapply G1 criteria for scope changes before editing shared code. Run `<dt> transition-state --key <KEY> --to code --next "implement G2 changes and reverify" --reason "user added work at G2"`. Resume phase 3. Run affected slice checks, test-real when enabled, phase 4 with refreshed evidence and phase 5 from step 1 against the updated diff. Present a fresh G2 only after updating the report. A request for clarification alone leaves G2 open.
   5. Apply [G2 completion](#g2-completion). When cleared for a commit: `<dt> transition-state --key <KEY> --to ship --gate g2 --next "phase 6: source check, then commit" --reason "G2: <decision basis>"`.

## Short G2

For a bug with zero slices, verify the verdict and supporting commit or owner decision for every AC. Complete the docs-only report. Run `<dt> check-report --key <KEY>` and `<dt> check-ship --key <KEY>`. Present verdicts, report and commit message. Continue at step 7.5. New implementation work follows step 7.4.

## G2 completion

- Applicable checks pass on current inputs. Each AC has evidence or a documented permitted gap.
- Each finding has a disposition, and each review gap that touches an AC, behavior or safety has the user's decision in section 4.6 (`check-report` and the move to ship refuse it otherwise). Blocking failures and outstanding material decisions keep the gate open. Record the pending action in `next`.
- At target `review`, deliver the report, write the [ticket retro](7-publish.md#ticket-retro) and retro note uncommitted, and leave `phase: "g2"` with G2 unset. Resume only within the saved limit.
- For a commit, verify the scope and decision under [Gates](../SKILL.md#gates). Step 7.5 records G2 and enters ship.
