# Phase 3 — test-driven code

Who runs it: SKILL.md → *Sub-agents* (keep small slices local and assign at most one writer per active slice).

**Read only:** `state.json` (`next`, the `handoff` of the slice's `dependsOn`), the slice row in plan section 0, its AC rows in plan sections 1–2 and spec sections 2 and 5, the project's standards and test docs (config `docs`), and the project gotchas the topic needs (`paths.gotchas`). Another slice's code: search its signature. The report and the whole spec / plan stay closed.

Use the `tdd` companion skill: tests first, then code, in thin steps. The seams it asks you to confirm are the slice's rows of the plan test table, approved at G1: build on them as confirmed. A test already green on `HEAD`, because the old behaviour gives the same result, proves the change only by going red when you revert the part it guards: show that instead. For an additional test of the same AC, update the plan and test design and rerun trace and design checks. Escalate scope changes under *Needs user*.

**Bug ticket:** the slice is the fix phases of `diagnosing-bugs`. Turn the minimised repro into the regression test at `state.bug.seam`, see it red, fix the root cause, see it green, re-run `state.bug.redCommand` on the original scenario. Before the slice check, search for every tag in `state.bug.debugTags`: none may remain.

## One slice per pass

Two slices run at once only when neither slice's files select the other's tests (capability `related-tests`, or the project's naming rule): otherwise one slice's red TDD test turns the other's gate red.

Work only on `state.currentSlice` (unset → the first slice not `done` whose `dependsOn` are all `done`). The main session sets the slice `status: "code"` and `startedAt` before it hands the slice off, so a cleared context right after still shows `SLICE OPEN`.

Give the slice check its `--handoff` (≤ 5 lines: exports, decisions, notes for later slices): when green it stores the handoff, sets the slice `done`, names the slices that can start and makes the first one `currentSlice`. A slice sub-agent returns here and passes `CLEAR NOW` on: only the main session acts on it.

Then the main session evaluates *Needs user* items under SKILL.md → *Gates*, reaches the clear point and starts `currentSlice`. After the last slice it runs the `final` check.

## Inside a slice

- Build in the order the project's standards give (default: types → data access → logic → UI → states → edge cases and permissions).
- Write / extend the test next to the source → see it fail → implement → green. While coding, run only the test file you changed (config `commands.testFile`); the full slice check runs once per slice.
- Cover the layers the plan picked for each AC. Test only behaviour the ticket adds or changes. A legacy test of a slice file that breaks is rewritten to the project's current test style in the same slice.
- Capability notes: `e2e` → `capabilities/e2e/CAPABILITY.md` before writing a spec; `design-assets` → its file for colours and icons; `visual` → its file before a visual TC.
- **A red test outside the slice's ACs:** prove whether it is pre-existing on HEAD in a throwaway worktree (`git worktree add <tmp> HEAD`, install dependencies the way the config's `commands.install` says, run the same test there three times, `git worktree remove --force <tmp>`), so the ticket's work tree stays as it is. Red on HEAD, or red only under parallel load → *Needs user* with the evidence; the user's yes goes to `state.acceptedRedTests` (`id`: the TC id, or the part of a unit test's title that names it) and the slice check leaves it out, through the config's `commands.testExclude` (unit) or `commands.e2eExclude` (E2E).

## Slice check

One command, one call. It runs the config's commands (lint, typecheck when fast, the selected tests, the slice's E2E specs) plus every enabled capability check, writes full logs to `.delivery/<key>/logs/gate/<label>/` and prints a short table. Green is claimed only from its `GATE GREEN` line:

```bash
<dt> slice-gate --key <KEY> --label <slice> --files <the slice's files, comma-separated> --handoff "<text>" [--specs <the slice's E2E specs>]
```

`--specs` runs through `commands.e2eSpecs`, whatever the runner (Playwright, or an API suite on Vitest) and whether or not capability `e2e` is on. `RED tests — test files not found` → correct the path in `--files`.

`NOT_RUN` → follow `reference/verification.md`. `GATE RED` → read only the failing rows; open the named log only when that is not enough. Fix, run again.

After the last slice, run it once over every changed file with `--label final --trace-no-real` (adds `check-ac-trace --no-real`) and, when the ticket has E2E specs, `--specs <all of them>`: the gate runs no spec it is not given.

## Done when

- Every slice is `done` with its `handoff`; the `final` check printed `GATE GREEN`.
- Bug with a `redCommand`: green on the original scenario, no debug tag left.
- `<dt> transition-state --key <KEY> --to <test-real when real-api is on, else verify> --next "<next phase action>" --reason "all slices and final check green"`.
