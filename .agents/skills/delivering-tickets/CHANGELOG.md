# Changelog

All changes to this skill. Versions follow semver; the `version` in `SKILL.md` frontmatter matches the latest entry.

## 0.7.0 (2026-12-27)

Fewer tokens per ticket: shorter sessions and fewer calls.

- At a clear point (G1 closed, a slice done, evidence complete) `dt` prints `CLEAR NOW` when the context of a Claude Code session is over 120k tokens, and the skill then asks the user to `/clear` and run the ticket again. `DT_CLEAR_ABOVE` changes the limit, `0` switches it off. Other hosts, sessions without a person and unreadable transcripts go on as before.
- `transition-state` runs the checks of the phase it leaves and prints only what is red: `check-state`, `check-test-design` and `check-ac-trace` before G1; these with `check-scope` and `check-verification` before review; all of them with `check-report` before G2. The phase files no longer ask for separate calls. Tickets without slices are checked as before.
- `transition-state --set` / `--push` saves fields in the same write. `slice-gate --handoff "<text>"` closes the slice when its checks are green, names the slices that can start and makes the first one `currentSlice`, so a session cleared at that point starts with it. A handoff over 5 lines is refused.
- `start-run` prints `ROUTINE auto-dev-routine` when that command is on the machine. `reference/routine.md` then uses it to start and close markdown tickets and to open and follow PRs. Without it nothing changes.
- Eval cases 42–45.
- Upgrading: a ticket with slices that reached review under 0.6.3 with a red mechanical check is now refused at the move to G2.

## 0.6.3 (2026-12-23)

Lessons from be-demo retro 7 (15 tickets).

- `collect-evidence` matches a TC id key to a title that holds it as `[TC-…]` anywhere, not only at the start: `BR-AUTH-05: … [TC-AUTH-012]` maps by `TC-AUTH-012`. It prints `WARN map keys no result matched` for a test key that no result of this or an earlier run names, and refuses (exit 2, files unchanged) an `evidence-map.json` written AC → test or whose value holds no AC id.
- A map key is a test file only when it matches `testFilePattern` and has no spaces, as in `check-ac-trace`: a title with `/` (`weight is in g/m`) is a title (#16).
- `check-ship` leaves the base's commits out of the branch range: after a rebase onto the base, `origin/<branch>` is behind and those commits are not foreign.
- `check-staged` looks for a focused or skipped test in the lines the commit adds, not in the whole file: a skip already on the base no longer blocks every commit to that file.
- `start-run --key 83` resolves a bare tracker id to the one state folder or ticket file that starts with `83-` and prints `KEY 83-suits`; several matches are listed and nothing starts (#17).
- `set-state` refuses a path with `[` or `]` (`slices[0].status`) instead of writing a literal key (#18).
- `slice-gate` lints only the source files among `--files`; a slice of data and doc files skips lint instead of failing it. Label `retro` checks the uncommitted changes, without the ticket's commits or scope.
- Phase 2 reads the project gotchas on test design before writing `test-design.json` (#19) and says how evidence-map keys match titles. `reference/rules.md`: run a check so its exit status reaches the next command, never through a pipe.

## 0.6.2 (2026-12-23)

Lessons from fashion-store-cms retro 2 (12 tickets).

- The ticket's own markdown file is no longer a verification input: a status or result note written there after full verify keeps `check-verification` OK. Its AC changes still go through the source check.
- `collect-evidence` maps an `evidence-map.json` key `<test file>#<test name>` to the result of that test in that file; it used to fail it as a missing test file. It also reads a script's own results, `{"tests":[{"title","status","error"}]}`, so an AC that only a real-API script proves reaches the evidence index.
- Config `instructionBlocks: false` for a project whose own instructions point at the flow (an overlay skill): `onboard --verify` stops requiring the agent blocks and `--write-blocks` writes none.
- `onboard --verify` accepts `npm ci` and `npm i` as the package manager's own commands.
- Phase 2 step 3 lists the test data every check needs, browser checks included (seeded records, accounts with known credentials kept outside the repo, single-use links, a mail catcher, branches no browser reaches), and G1 asks it. Phase 3: a test already green on `HEAD` proves the change by going red when the guarded part is reverted.
- Eval cases 39–41.

## 0.6.1 (2026-12-23)

- Each ticket writes its own ticket retro (`templates/ticket-retro.md`, under `<paths.retro>/tickets/`, path in `state.retroFile`) and a one-line retro note when it is published, or at G2 for target `review`. Repairs add their rework rows. The periodic retro reads the ticket retros the notes point at; notes in the old 3–5 line format still count.
- Tickets of one request form a batch: their ticket retros share one folder, `<yyyy-mm-dd>+<KEY>+<KEY>…/`, one file per ticket, so batch branches never conflict on them. A ticket started after a cleared context finds its batch folder from the other tickets' state or published files. A conflict only in the retro queue keeps both lines without a Repair.
- Code ships only after the two-axis review is reported: report section 4 states how it ran (every row) and lists review gaps in 4.6; G2 asks each gap that touches an AC, behavior or safety. `check-report` refuses a ticket with slices without fresh logs of both axes, and from G2 on without the user's decision on such a gap. `transition-state` runs it on the move to ship.
- Upgrading: a ticket with slices that reached review under 0.6.0 reruns phase 5 step 6 to fill section 4 before it ships.
- `check-scope` and the verification inputs leave ticket retros out; `check-staged` scans them for tokens; `check-state` and `set-state` keep `retroFile` under `<paths.retro>/tickets/`. Configured folders and plumbing paths accept a trailing slash, `./` and backslashes.
- The glossary lists `publish` as a phase.

## 0.6.0 (2026-12-21)

- Record review, commit, push and PR endpoints independently of push timing. Restore the limit before resuming a ticket.
- Track publication observations outside the working tree, check provider revisions and CI evidence, and reopen slices for repair. Preserve legacy done recovery.
- Route zero-slice bugs through short G2, distinguish AC blockers from pending decisions and validate all delta work lists.
- Check required CLI options in agent instructions and extend cross-host acceptance scenarios.

## 0.5.0 (2026-12-19)

- Run an optional project script when a `gate.verification` rule matches.
- Phase 1 recommends commit or stash over keeping other work in the tree: whole-tree checks still read a kept file.
- G1 asks every choice the plan already shows, instead of leaving it for G2.
- Two slices run at once only when neither selects the other's tests.
- Review rounds write their notes within the plan and report size caps.
- A process started for a check is stopped by its PID and its port confirmed free.
- Real-API tests that change and restore a record save original non-sensitive values first, restore in `finally`, and reconcile pending restores on the next test-real run.
- E2E red only on timeouts under machine load is rerun with one worker before code changes.

## 0.4.0 (2026-12-18)

- Preview required verification by path. Missing required checks fail the gate. Full verification records outcomes, exit codes and elapsed time. Tickets with slices require current verification before review, G2 and ship.
- Restrict workers by role, delegate selectively and require assertion-level evidence during Spec review.
- Audit project skill locations, test manager conflicts and lockfiles during onboarding.
- Report observed delivery metrics and feed repeated failures into cross-agent regression cases.

## 0.3.0 (2026-12-18)

- Choose question, delegation, continuation and command tools from the active session. Record how the two review axes ran.
- `start-run` rejects unknown hosts and flags cross-agent handoffs. Existing ticket state remains readable.
- `companion --name` resolves matching instructions on demand using the new content lock. Inventory moved from `start-run` to `companion`.
- Reopen G2 work through code, verification and review. Reject approvals on unrelated transitions.
- Add cross-agent scenarios and integration tests for handoff, companion resolution and G2.

## 0.2.3 (2026-12-17)

### Fixed

- **`onboard --verify`** reported `commands.testExclude` and `commands.e2eExclude` as commands that are not on PATH (`FAIL command testExclude: -t not on PATH`). They are options the slice check adds to `commands.testFiles` and `commands.e2eSpecs`: they now show as `OK option …`, or `FAIL option …` when the command they belong to is not set.

## 0.2.2 (2026-12-17)

### Fixed

- **G2 after rework:** an earlier G2 approval no longer lets reworked code ship; entering `g2`, or leaving `respec` for work on the code, clears it.
- **`slice-gate` after a commit:** without `--files` it also tests the files of the commits in `state.commits`; it used to select nothing and print `GATE GREEN`.
- **`slice-gate --label verify` / `review-rN`:** a changed spec that was not passed with `--specs` turns the check red when the plan lists one of its test ids in the E2E or Visual column. A spec with only real-API ids is left to test-real; a spec the plan does not name shows as a `SKIP e2e` row.
- **Accepted red unit tests** are left out of the gate through the new `commands.testExclude`. `{pattern}` is a regular expression of the ids (Jest, Vitest), `{patternGo}` the same with `_` for spaces (Go subtest names), `{patternOr}` joins them with ` or ` for `pytest -k "not ({patternOr})"`. `{exclude}` in `commands.testFiles` or `commands.e2eSpecs` places the option, for a command such as `… {exclude} {files} | tee log`; without it the option goes at the end. An id that cannot go into the option safely is refused, only when an option takes it.
- **Token check:** GitLab (`glpat-`), Slack (`xoxb-<digits>-…`) and more GitHub token shapes are caught.
- A `wip-commit` blocker passes `check-ac-trace`, as a `continue` one does.
- The `commit-msg` hook accepts the key of any ticket under `paths.state`, so markdown tickets can be committed. Projects get it with `install-hooks --upgrade --write` (ADR 0008).
- A respec that changes no AC after the ticket commit can go on to `done`.
- `check-ac-trace` finds a new, untracked test that the plan names by file name only.
- `check-ac-trace` also checks a test id that ends a sentence (`TC-A-001.`); it used to skip it silently.
- A bug line fixed on the base branch has its own owner value, so it needs no test.

### Added

- `onboard --scan` proposes `commands.testExclude` for the detected runner (Jest, Vitest, pytest, Go) while it is missing; `start-run` does so when the ticket has an accepted red unit test.
- `start-run` prints `HOOKS of this project run dt <version>` with the upgrade command when the project's hooks pin an older `dt`; the pin still moves only with `install-hooks --upgrade --write`.
- CI installs pytest and runs a real pytest exclusion on the three systems.
- Config `paths.overlay`: a file of the project's own rules, such as a project skill that runs this one. `start-run` prints `READ <file>` in every phase, so the rules apply even when the agent starts this skill directly; a missing file is `CONFIG INVALID`.
- `start-run` prints `DOCS <entry>: <path>` for the config `docs` entries the phase reads (`reference/rules.md` → *Project files the flow reads*); a folder lists its markdown files, sub-folders included, and a missing path says so. Sub-agent prompts carry these lines.
- Config `git.pushRejected` (`merge`, default, or `rebase`): how phase 7 takes in the remote branch after a rejected push.

## 0.2.1 (2026-12-16)

### Fixed: lessons from be-demo retro 5

- **`check-ac-trace`** reads a backticked name in the unit column as a test file only when it matches `testFilePattern`; `Promise.all` or a function name no longer turns the trace red.
- **`collect-evidence`** maps an AC to a verify-gate step: an `evidence-map.json` key `step:<step name>` (e.g. `step:script:conventions`) is PASS when that step is GREEN in the verify summary, so an AC proved by a command needs no hand-written JSON.
- **`start-run`** warns about uncommitted files of other tickets under the ticket, state and evidence folders: they follow every branch switch.
- **Phase 1:** a ticket delivered again on a new branch, after its earlier code merged, takes the new branch point as `sinceRef`.
- **`reference/blocker.md`:** an AC that only a release can prove, with `real-api` off, is a runnable check plus a `continue` blocker, and each open AC needs its own `state.blocked` item.

## 0.2.0 (2026-12-16)

### Added: `dt update`

- `dt update` moves the installed skill, `dt` and the companions to the latest release, and prints the changelog in between. `--check` only reports (exit 1 when there is a new version), `--project [--dir <root>]` updates the copy of one project, and `/delivering-tickets --update` lets the agent run it.
- The install scripts take the latest release instead of `main` (ADR 0010); `DT_REF` still names a branch or tag, also to go back to an older version. Copies cloned from `main` move to the release when you rerun the install command.
- An update stops with nothing changed when the skill folder has uncommitted changes, unpushed commits or a development branch, or when the new `dt` cannot be downloaded and verified.
- Project hooks keep their pinned version; the update prints the upgrade command when it is older.

## 0.1.1 (2026-12-16)

### Changed: Rust only, no Node.js

- Every command, hook, capability and installer is now part of one executable, `dt`. All `.mjs` files and `package.json` are gone; the skill needs Git and `curl` only. There is no compatibility period (ADR 0007).
- **Projects set up earlier:** replace `node {skill}/…/<name>.mjs` in `delivery.config.json` by `{dt} <name>` (`start-run` and `onboard --verify` list each one), and run `install-hooks --upgrade --write` to move from the copied Node.js hooks to `dt`. Ticket state and other config fields stay as they are.
- Project hooks run a pinned `dt` through `dt.sh` and `dt.lock`, offline after `sh .delivery/hooks/dt.sh setup` (ADR 0008). `install-hooks --upgrade` moves the pin.
- Companions are installed by Git; a collection managed by `npx skills` stays with npx, and `install --npx` chooses it for a fresh install (ADR 0009).
- `install.sh` and `install.ps1` download `dt` for this machine and verify its checksum, or build it with cargo when there is no release.
- CI runs the Rust checks on three systems; a `v*` tag builds and publishes the six release binaries.

### Changed: lessons from an API project

- **`slice-gate --specs`** runs `commands.e2eSpecs` whenever it is set; capability `e2e` governs browser evidence only. A project that set the command with the capability off now runs those specs. Without the command the gate prints `SKIP e2e`.
- **`slice-gate`** is red when a test file in `--files` was never in the project, or cannot run because `commands.testFiles` is missing. A test the ticket deleted is not a problem.
- **`collect-evidence`** reads Vitest and Jest JSON next to Playwright JSON, and a test id may be followed by a space or `(`. A test file that fails to load, or in `beforeAll`, turns its tests to FAIL instead of leaving the PASS of an earlier run.
- **`check-ship`, `start-run`, `check-ac-trace`:** a slug key such as `107-shared-store` is also found by the id it starts with (`git.keyPattern`): `(#107)`, `(107)`, `[107]`, `107:`.
- **`start-run`** prints `READ <file>` for each project gotchas file in code, verify and review.
- **`check-scope`** expects changes to the ticket's own markdown file.
- **`docLimits`** count characters instead of bytes, so accented text has the same room.
- Phase 6 closes the ticket in its own PR when config `docs.ticketFlow` names how; commit bodies wrap at 100 characters. Onboarding looks for that rule.
- The final check and the review rounds also run the ticket's E2E specs (`--specs`), and the plan has a layer for API specs.

### Changed: shorter instructions

- `SKILL.md`: the phase table keeps phase and output; `dt` prints the file to read, and the phase file names its companion skills. The language rule lives in `reference/rules.md` only.
- `reference/capabilities.md`: one table (phases, command, when off). Detection lives in each `CAPABILITY.md`; the source-skill column is in `docs/DESIGN.md`.
- `phases/1-spec.md`: the default answers have their own section. The list of user-owned state fields lives in `reference/sub-agent.md`.

### Fixed

- **Shipping with `one-commit`:** `check-ship`, `start-run` and `check-ac-trace` follow a ticket commit through an amend or rebase by its author date (`state.commits[].date`, now the full `%aI` date), so phase 7 no longer ends in `SHIP RED`; `start-run` prints `COMMIT MOVED`. The pushed commit now holds `phase: done`. Entries with only a day behave as before.
- **`save-snapshot`:** a changed text goes to `<name>-<version>.md` and the old snapshot stays, so respec can compare them. Without `--version`, a changed text gets its hash as version instead of keeping the old number.
- Work added at G2 goes back through `review`; a blocker is stored after the user decides, not before.
- One rule each, where files disagreed: the source check (every content change → respec), a red test outside the ticket (prove, then ask), the `google-docs` kind (was also `gdocs`), and document paths (the config's `paths` win).
- File names with accents or other non-ASCII characters are read correctly by the scope, trace, staged and test-title checks and by the `pre-commit` hook.
- `collect-evidence --results a.json b.json` is an error; the second file used to be ignored. Repeat the flag per file.

### Added

- `config/defaults.json`: the config defaults.
- `README.md`: global install, update and uninstall for Claude Code, Codex and Copilot.
- `install.sh` (macOS, Linux, Git Bash) and `install.ps1` (Windows): one-command install, global or `--project` / `-Project`; rerunning updates the clone.
- `scripts/install.mjs --project [--dir <root>]`: links under the project and installs missing companions there (no `-g`); notes skill folders that are not git-ignored.
- `GLOSSARY.md`: the flow's fixed terms.
- ADRs 0001–0006: core flow plus capabilities, one source folder for three agents, guards as git hooks, agent-neutral text with adapters, committed ticket state, lessons split between project and skill.
- `docs/DESIGN.md`: the agreed design and build order.
- `SKILL.md`; phases `1-spec`, `1-bug`, `respec`, `2-plan`, `3-code`, `4-verify`, `5-review`, `6-ship`, `7-done`.
- `reference/`: rules, state, resume, source-check, sub-agent, blocker, test-design, companion-skills, retro, capabilities, onboarding, onboarding-checklist, agent adapters for Claude Code, Codex and Copilot.
- `templates/`: spec, plan, report, commit-msg, gap, external-request, retro, onboarding, agent-block.
- `scripts/` (Node ≥ 18, no dependencies): `start-run`, `state-machine`, `transition-state`, `set-state`, `check-state`, `spec-decision`, `slice-gate`, `check-scope`, `check-ac-trace`, `test-rule-engine`, `check-test-design`, `test-design-trace`, `tc-ids`, `ac-types`, `ac-coverage`, `test-titles`, `check-report`, `report-quality`, `check-ship`, `check-staged`, `source-fingerprint`, `check-source-fingerprint`, `collect-evidence`, `evidence-prune`; shared helpers in `scripts/lib/` (config, git, markdown, state I/O, agent detection, companion-skill check, test fixtures).
- `capabilities/`: `CAPABILITY.md` for all 12 capabilities, `real-api/PHASE.md` (phase test-real), and generic scripts: `check-i18n-keys`, `check-boundaries`, `scoped-typecheck`, `related-tests`, `api` + `check-schedule` (real-api), `check-contract`, `save-snapshot` (doc-source), `sample-px` + `match-icon` with a dependency-free PNG decoder (design-assets); Playwright `evidence.helpers.ts` template (e2e).
- `scripts/lib/imports.mjs` (import specifiers for JS / TS / Python), `ticketBase()` in `scripts/lib/git.mjs`; `slice-gate.mjs` fills `{skill}` in config commands.
- `config/delivery.config.schema.json` and `scripts/lib/schema.mjs` (dependency-free validator); `start-run` prints `CONFIG INVALID` lines. New config fields: `git.keyPattern`, `git.exemptSubjectPattern`, `guards.attributionPatterns`, `guards.gitHooks`, `paths.hooks`, `paths.onboarding`, `devUrl`.
- `hook-templates/` (+ `HOOKS.md`): self-contained git hooks `commit-msg`, `pre-commit`, `pre-push` reading `delivery.config.json`; Claude Code hooks `track-edits`, `verify-on-stop`.
- `scripts/install-hooks.mjs`: plan by default, `--write`, `--merge`; wires husky or plain git hooks, prints snippets for lefthook / pre-commit, adds Claude Code hooks to `.claude/settings.json`; never overwrites a project-owned copy.
- `scripts/install.mjs`: `--check`, plan, `--apply`, `--companions`; links the skill for Claude Code, installs / updates the companion collection with `npx skills`, reports plugin duplicates and collection skills not yet reviewed.
- `scripts/onboard.mjs`: `--scan` (checklist, package scripts, capability signals, git conventions, hooks, `.gitignore`, instruction blocks), `--write-blocks [--create]`, `--verify`.
- `reference/companion-skills.md`: `setup-matt-pocock-skills` (onboarding), `retro` (retro gate; read, since it is user-invoked only; approved 2026-12-14) and a *Reviewed, not used* list.
- Script tests: `npm test` (`node --test`, scripts and capabilities), 149 tests.

### Changed

- Companion skills are installed with `npx skills` for every agent; agent adapters invoke them by their bare name. Codex gets no agent hooks.
- `templates/agent-block.md` uses `{placeholders}` filled by `onboard.mjs --write-blocks`.

### Fixed

- Shipping checks match whole ticket keys and retain Git filenames with spaces, Unicode and renames.
- State writers reject concurrent changes. Ordinary resume requires resolving outstanding wait blockers.
- Startup lists shared rules once. Lite delegation follows the phase table. CLI tests isolate agent detection from the host session.

- `check-report.mjs`: the header's `Results` row was never found (blank column titles), and a section 7 code block holding only its language tag passed.
- `api.mjs` (real-api): a role's own token source now wins over the default `auth.tokenEnv`.
