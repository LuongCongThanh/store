# Rules (all phases)

## Commands

- `<dt>` is the prefix on the `DT` line that `start-run` printed (a sub-agent finds the line in its prompt): `<dt> check-state --key <KEY>`. Run it from the project root; PowerShell calls a quoted path with `&`. `<skill>` is the folder that holds `reference/`.
- Supply `--key <KEY>` for ticket commands even where abbreviated. Inventory, companion lookup, installation and `test-titles` run without a ticket key.
- Keep that one prefix for the whole run. A red check or a refused write is a result: fix its cause, then run the same command again.
- A check passes its own exit status to the next command: chain on it directly, as in `<dt> slice-gate --key <KEY> --label <label> && <next command>`, and read the summary file it names to see less output. A pipe in between (`| tail -1 &&`) passes on the exit status of `tail`, so the next command runs after a red gate.

## Paths

`docs/tickets/`, `.delivery/`, `evidence/`, `docs/delivery/…` and `docs/adr/` in these files and their commands are the defaults of the config's `paths`. The project sets another → use that one everywhere; `dt` already does.

## Scope

- **Scope = the ACs + what the user asks.** Change code only where an AC or the ticket's API contract requires it. A mockup shows how an AC looks; a mockup element with no AC is a G1 question. Lines that render or trigger an AC's outcome are the ticket's, old or new, and so are lint / type errors on lines the ticket changes. Other pre-existing issues go to the report.
- **The user can widen scope.** A change the user asks for is done: record it in `state.userRequested` and the report section *Requested changes*, test it like an AC change, and keep it through review.
- **Plan = the file list.** A file the ticket needs but the plan does not name → add it to its AC's plan row first. `check-scope` flags changed files that are neither planned, user-requested nor ticket plumbing (tests of planned files, the ticket's own markdown file, ticket docs, `.delivery/<key>/`, `evidence/<KEY>/`, glossary, ADRs, the retro queue, ticket retros).
- **Shared code** (the config's `sharedPaths`: code other features import) follows the G1 scope criteria in SKILL.md, keeps the old behaviour as the default, and runs its consumers' tests.

## One home per kind of knowledge

| Knowledge | Home |
| --- | --- |
| Ticket decisions | spec section 5 (`spec-decision`) |
| Long-lived decisions | ADR in the project's ADR folder, via `domain-modeling` |
| Domain terms | the project glossary (`glossaryPath`, default `GLOSSARY.md`) |
| How to build | plan (lite: spec section 6) |
| Results | report (latest result per section, overwritten) |
| Project traps | `docs/delivery/gotchas/` (config `paths.gotchas`) |
| Project rules that change the flow | one overlay file (config `paths.overlay`), e.g. a project skill; it wins where it differs |
| Machine-checkable rules | a test, script, lint rule or guard |

## Docs

- `docs/tickets/<KEY>/<KEY>-{spec,plan,report}.md` from `templates/` (lite: no plan), in the config's `language`, concise, never a translation of the ticket. Size caps in characters (config `docLimits`): spec 8192, plan 8192, report 10240 (`check-report` and `check-ac-trace` fail above them).
- When they apply: `<KEY>-gap.md` (questions for the product owner, design or another team; written in the language those readers use), `<KEY>-ui-gap.md` (mockup vs built, capability `design-assets`).
- Commit messages follow the project's convention (config `git.commitFormat`), in English unless the config says otherwise.

## Talking to the user

- Every message (gates, *needs user*, summaries) in the config's `language`. Keep `GLOSSARY.md` terms, ids, file names and commands as they are.
- An id the user did not write gets its meaning beside it: `TC-LOGIN-003 (khóa tài khoản sau 5 lần sai)`, `AC03 (lọc theo ngày)`.

## Tests

Invoking this skill is the request to run tests, in phases 3–5, and only for the code the ticket edits:

- Unit / component tests: the files `slice-gate` selects (capability `related-tests`, or the project's naming rule). No folder or module sweep, no coverage run unless the user asks.
- E2E (`commands.e2eSpecs`): the ticket's changed specs; real-API tests (capability `real-api`): the TCs of its ACs.
- A red test outside the ticket's ACs: prove it on HEAD and ask the user (`phases/3-code.md` → *Inside a slice*). Accepted → `state.acceptedRedTests`, one report line, then move on.
- Never weaken or delete an assertion to make a test pass. Source wrong → fix the source; test outdated → update it and say why in the report.
- A process you start for a check (dev server, preview, mock server) is stopped by its PID right after the check; confirm its port is free before the next start. A tool's own stop may leave the child running, and some dev servers allow one per project.
- Never add a focused or skipped test (`.only`, `.skip`, `xit`, the patterns in config `guards.forbiddenTestPatterns`).

## Blockers

An external dependency (backend defect, missing data, another team's work, an unavailable service) that stops an AC → `reference/blocker.md`.

## Token economy

Read only the current phase inputs. Keep long-lived changes to agent instructions or memory subject to the user’s approval.

- State fields: `<dt> set-state --key <KEY> --set <path>=<value> --push <path>=<value>`, several in one call; it writes atomically and undoes a write that breaks `check-state`. Phases: `transition-state`. Decisions: `spec-decision`. Markdown docs: the agent's file-edit tool (inline shell strings lose backticks and backslashes).
- Long output goes to a log file under `.delivery/<key>/logs/` and only its summary is printed; run commands as the phase files write them. Pass → summary line; fail → the failing block, then more of the log with a search or a ranged read.
- Logs under `.delivery/<key>/` are committed: keep them short (summaries, failing blocks), never full raw output.
- Keep tokens, secrets, `.env` values and full JSON payloads out of output, state and logs.

## Project files the flow reads

The config's `docs` block (written at onboarding) names the project's own instructions: agent instruction files, coding standards, test playbook, naming conventions, E2E conventions. A phase that says "the project's standards" reads exactly those files, nothing guessed. `start-run` prints the ones the phase needs as `DOCS <entry>: <path>` lines; a folder lists its files, read the ones the work touches. Other entries are the project's own: its overlay (`paths.overlay`) says when to read them.
