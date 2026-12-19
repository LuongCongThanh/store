# Phase 4 — verify and evidence

Follow SKILL.md → *Sub-agents* for delegation. If test-real ran, continue in the same session. Goal: proof, per AC, that it holds, stored in `evidence/<KEY>/` and summarised in report section 2.

## Steps

1. **Final checks.** Read [verification rules](../reference/verification.md). Preview the full check list and resolve missing requirements before collecting evidence.

   ```bash
   <dt> verification-plan --key <KEY> [--specs <ticket specs>]
   <dt> slice-gate --key <KEY> --label verify --trace [--specs <the ticket's E2E specs, comma-separated>]
   ```

   It runs lint, typecheck (capability `scoped-typecheck` splits errors into ticket-caused and pre-existing), the ticket's tests (uncommitted files and the commits in `state.commits`), the E2E specs given with `--specs`, and every enabled capability check, and writes a short summary per command to `.delivery/<key>/logs/gate/verify/`. A changed spec that the plan names in its E2E or Visual column and that is not given turns the check red; pass every one. Real-API specs run in test-real. Ticket-caused red → back to phase 3 rules, fix, run again. A red test outside the ticket's ACs → `phases/3-code.md` → *Inside a slice*. Pre-existing lint or type errors → report section 5.
2. **Record** the ticket's E2E specs once, as JSON for step 3. Capability `e2e` on → the evidence settings of `capabilities/e2e/CAPABILITY.md`. Off, with `commands.e2eSpecs` set → the project's own runner with its JSON reporter, e.g. `<e2eSpecs> --reporter=json --outputFile=.delivery/<key>/logs/e2e.json` for Vitest. With `evidence.media: false`, record no screenshots or video: the run's text result is the evidence. Real-API evidence is test-real's green run; record nothing again unless its code changed after that run.
3. **Collect:**

   ```bash
   <dt> collect-evidence --key <KEY> [--results <JSON of step 2>]
   ```

   It writes `evidence/<KEY>/INDEX.md` (one row per test: AC, test, kind, PASS / FAIL + first error line, files), prints `WARN test file failed` for a Vitest or Jest file that broke outside its tests (those tests count as FAIL: fix and record again), copies the short verify logs, and, when `evidence.media` is on, the screenshots / video of each mapped E2E test, named after what they show. Each test keeps only its latest run (`evidence-prune`); a removed AC's folders are deleted. A file over `evidence.maxFileMB` (default 5) is listed under `LARGE` and asked about before the commit.
4. **Check evidence coverage.** Read `evidence/<KEY>/INDEX.md`. Match each AC to its passing result. Phase 5 checks the actual assertion. Point the user to media that needs visual judgment and mark anything still unverified. Fix gaps: an unblocked AC with no PASS row → its test is missing from `evidence-map.json` or failed; a test title that does not state its outcome → rename it and re-collect. A blocked AC needs its complete blocker (`reference/state.md`) and request instead of a PASS row.
5. **Report section 2** from the index: every unblocked AC points to its evidence; every blocked AC points to its request and says why no PASS exists. Put what the user should look at first on the *Look first* line. Run `<dt> check-verification --key <KEY>`. A verifier returns the outcomes, evidence paths and gaps here. The main session runs `<dt> transition-state --key <KEY> --to review --next "phase 5: mechanical checks and review" --reason "verify and evidence complete"` and prints the clear point.

## Done when

- The full verify gate printed `GATE GREEN` and `check-verification` printed `VERIFICATION OK`. Disclose every optional skip and accepted exception.
- Every AC has a PASS row in `INDEX.md`, or a complete blocker with `decision` `continue` or `wip-commit` and a request.
- Report section 2 links every AC to its evidence or request. Phase 5 runs `check-report` after completing all seven sections.
