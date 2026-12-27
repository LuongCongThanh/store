# Routine tool

Read when `start-run` prints `ROUTINE auto-dev-routine`. One call of this command replaces a fixed series of `git` and provider calls. Run it from the project root. Its first word is the result; exit 0 is done, 1 needs a fix or a decision, 2 means it could not run. On exit 2, or for a ticket or provider it does not support, follow the phase files as written.

| Step | Command | Then |
| --- | --- | --- |
| Phase 1 step 0, markdown ticket without a branch | `auto-dev-routine start <KEY> [--kind fix]` | Go on in the worktree it prints. It reuses an existing branch or worktree, installs dependencies and sets the ticket `in-progress`. |
| Closing a markdown ticket, when the project's `docs.ticketFlow` allows it | `auto-dev-routine close <KEY> --pr <number>` | `REFUSED` names each open criterion or red check and leaves the files as they were. Commit what it changed with the ticket. |
| Reconcile step 3, no PR yet | `auto-dev-routine open-pr --title "<title>" --body-file <file>` | It checks the rules of the project, pushes the branch, and creates or updates the PR. All steps before a push still come first. |
| Monitor | `auto-dev-routine follow-pr <number> --no-merge` | It waits without output and prints one result. Leave out `--no-merge` only when the project's instructions authorize the agent to merge. |

`follow-pr` replaces polling. Record only its result with `publication`: `READY` → `ready-to-merge` after the re-read that status requires, `RED` → `ci-failed` (it names the job and the first error), `MERGED` → `merged`. `CONFLICT` → [Repair](pr-ci.md#repair). `HELD`, `CLOSED` and `TIMEOUT` → report them.
