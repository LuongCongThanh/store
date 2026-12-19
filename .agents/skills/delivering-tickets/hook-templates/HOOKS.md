# Hooks

The hooks are `dt` subcommands, so every project runs the same guards without a copy of their source. `<dt> install-hooks` puts three files in the project (`paths.hooks`, default `.delivery/hooks/`), all committed:

| File | Is |
| --- | --- |
| `dt.sh` | launcher (from `dt.sh` in this folder): runs the pinned `dt` from this machine's cache, offline |
| `dt.lock` | the pin: version, release repo, SHA-256 per OS and CPU |
| `.gitattributes` | LF line endings for both |

People without the skill, an agent, Node.js or Rust get the same guards: each clone runs `sh .delivery/hooks/dt.sh setup` once, which downloads the pinned binary and verifies it. A missing or damaged binary blocks the git operation and prints that command. Why git hooks carry the guards: ADR 0003; why a pin and a cache: ADR 0008.

**Upgrade.** Updating the skill leaves the pin alone. `<dt> install-hooks --upgrade --write` moves it; commit `dt.lock`, then each clone runs `setup` again. A `dt` built from source pins only its own OS and CPU; colleagues on others need a pin from a release build.

## Git hooks: guards for every committer

| Hook | Blocks | Config |
| --- | --- | --- |
| `commit-msg` | a subject not matching `git.commitFormat` (`<KEY>` = `git.keyPattern`, or the key of a ticket under `paths.state`); AI tool names or attribution in the message | `git.commitFormat`, `git.keyPattern`, `git.exemptSubjectPattern`, `guards.attributionPatterns` (`[]` = off) |
| `pre-commit` | staged secret files, generated output, focused / skipped tests | `guards.secretPaths`, `guards.generatedPaths`, `guards.forbiddenTestPatterns`, `testFilePattern` |
| `pre-push` | a push to a protected branch, a force push, a new branch whose name breaks `git.branchPattern` | `git.protectedBranches`, `git.branchPattern` |

Wiring, by the project's hook manager:

- **husky** (`.husky/`): `.husky/<hook>` calls `sh "<paths.hooks>/dt.sh" hook <hook>`; an existing `.husky/<hook>` is an overlap: compared first, appended to only with `--merge`.
- **lefthook**, **pre-commit**: their config is edited by hand after approval; `install-hooks` prints the snippet (`MANUAL`).
- **none**: `core.hooksPath` or `.git/hooks/`, which git does not commit: each clone with the skill runs `<dt> install-hooks --write` again.

`config.guards.gitHooks` lists the hooks the project takes from the skill; a hook left out is covered by the project's own (decided at onboarding).

## Agent hooks: conveniences, Claude Code only

| Hook | Event | Does |
| --- | --- | --- |
| `track-edits` | `PostToolUse` `Edit\|Write\|MultiEdit` | remembers the files the agent edited (OS temp folder, per session) |
| `verify-on-stop` | `Stop` | runs `commands.lintFiles` on those files and `commands.testFiles` on their own tests; red → exit 2, the agent keeps working (one extra round at most) |

Added to `.claude/settings.json` next to the project's settings; an event that already runs a project hook is an overlap (compare, then `--merge`). Codex and Copilot get no agent hooks: `--agent-hooks codex` prints `SKIP`.

## From the Node.js hooks

Projects set up before `dt` hold `git/*.mjs` and `claude/*.mjs` copies. They keep working as they are (`LEGACY`). `<dt> install-hooks --upgrade --write` points the wiring at `dt.sh` and leaves the old files; a `NOTE` line names those to delete once their project-specific edits, if any, are moved to the config.
