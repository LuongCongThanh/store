# Migrate delivering-tickets to Rust

**Status, 2026-12-16: the port is complete and JavaScript is removed.** By the user's decision there was no compatibility period, so the parts of this plan about running both versions side by side (parity runs in CI, locks shared with JS writers, keeping entry points) no longer apply. The outputs recorded from JavaScript are the golden files in `rust/tests/golden/`. How a project moves over: [README](../README.md#project-đã-cấu-hình-với-bản-nodejs-cũ). Working on `dt`: [developer guide](../rust/README.md).

Still open: a hosted CI run on Linux and macOS, the first release (six targets, then installer and hook `setup` against it), `npx skills` against the real CLI, the Rust benchmark of section 7, and a pilot upgrade in one backend and one frontend project.

The rest is the plan as agreed, kept as a record; the files it names are gone.

Decisions cover [one Rust executable and migration](adr/0007-rust-cli-for-ticket-delivery.md), [release and project hook versions](adr/0008-distribute-dt-and-cache-project-hooks.md) and [Git and npx companion installs](adr/0009-support-git-and-npx-for-companions.md).

## 1. Establish the corrected JavaScript baseline

Start with the existing 150 tests. Add a failing case for each defect before changing behavior.

| Area | Change and acceptance case |
| --- | --- |
| Agent detection | In `scripts/lib/test-helpers.mjs`, remove inherited agent and session markers from the child environment before applying explicit fixture overrides. Verify unknown, Codex, Claude and Copilot detection, including missing and repeated session IDs. |
| Ticket identity | In `scripts/check-ship.mjs`, match complete keys according to the configured conventions. PROJ-10 must be foreign to PROJ-1. Include numeric references, Markdown slugs, known SHAs and merge exceptions. |
| Git paths | In `scripts/lib/git.mjs` and `check-ship.mjs`, preserve raw porcelain output and parse NUL-delimited records, including renames. Test the first unstaged path, spaces, Unicode and accepted pre-existing changes. |
| Blockers | In `transition-state.mjs` and `state-machine.mjs`, prevent ordinary resume while unresolved wait blockers remain, including when the flag is omitted. Test the last resolution, multiple blockers, WIP review, continue and respec against [the blocker rules](../reference/blocker.md). |
| State writes | Exercise two simultaneous updates to one ticket. Serialize the entire read, modify and write operation or report a conflict. Use unique temporary files and test interrupted writes. |
| Agent instructions | Reconcile Lite delegation with the phase table and adapters. Make `start-run.mjs` emit the required rules file once on new and resumed runs. Cover onboarding, blocked and done paths. Align the loop diagram with allowed transitions. |

**Done when** `npm test` passes in both an agent shell and an isolated environment. Record the corrected outputs and timings before starting the port.

### JavaScript baseline, 2026-12-16

Windows, Node.js v24.22.1. All 156 tests passed in Codex and with agent variables removed. Two writers using a shared snapshot produced one successful update and one explicit conflict. The corrected ship check reports `abc.txt` in full. The regression fixtures in `gate-ship`, `state` and `start-run` capture expected behavior.

Each timing includes a fresh Node process. Discard one warm-up and measure 21 calls per row on the same small temporary Git repository. Use the default configuration, a local feature branch with no remote, a Lite ticket in plan, local companion fixtures and one unstaged edit. Restore the original state before each call outside the timer.

| Command | Median (ms) | p95 (ms) |
| --- | ---: | ---: |
| Empty Node process | 35.0 | 40.7 |
| commit-msg hook | 41.4 | 43.5 |
| start-run | 121.9 | 127.7 |
| transition-state from plan to g1 | 52.1 | 56.3 |
| check-ship | 300.7 | 353.7 |

Repeat on the same host and fixtures when Rust is available. These timings cover a small repository only.

## 2. Create the CLI and compatibility harness

- Add a Rust crate under `rust/` with a committed Cargo.lock, one `dt` executable and testable library modules. Require the Rust toolchain only for development and builds.
- Inventory the 38 core modules, 14 capability modules and 7 hook files. Map actual entry points to subcommands and helpers to library modules. Keep the 18 JS test files and test helper as an independent reference. Keep the Playwright [TypeScript template](../capabilities/e2e/templates/evidence.helpers.ts) in its project runtime.
- Run the corrected JS and release-mode Rust commands on separate copies of each temporary fixture. Compare exit code, stdout, stderr, files, Git index and state. Normalize only fixture paths, timestamps and generated IDs. Use local stubs for remote actions. Never run both writers against a live project.
- Include success, check failure, malformed input and missing dependencies. Test spaces in Windows paths, Vietnamese text, CRLF and LF. Run the same fixtures in CI across the three operating systems.

**Done when** a deliberately changed exit code or state field fails the comparison, and a read-only command passes end to end.

The [Rust developer guide](../rust/README.md) records the module layout, commands and error handling differences.

## 3. Port configuration, state and resume

1. Port argument parsing, defaults, project discovery, agent detection and companion discovery. Preserve the order and meaning of `READ`, `PHASE` and `next`.
2. Read unversioned files as legacy input. Add schema version support to both readers before emitting version fields. The [config schema](../config/delivery.config.schema.json) rejects unknown fields. Keep legacy writes compatible with older installations and test upgrades on copies. Reject unsupported future versions before any write.
3. Port state checks, set-state, transitions, slice gates and start-run. Test all phase pairs, gates, real-api on/off, no-code bugs, blocker decisions and respec. Coordinate locks across JS and Rust writers during coexistence.

**Done when** an existing ticket resumes in Rust, receives an update, and resumes again through the supported JS command with no lost fields, decisions or history.

## 4. Port checks and evidence

Port document parsing and spec decisions, AC trace, test design, scope, reports, fingerprints, evidence collection and pruning. Check regex compatibility before adopting an engine. The existing AC check uses negative lookahead and projects can supply their own patterns. Include TC-1 versus TC-10 and user-defined branch patterns. Report unsupported patterns explicitly.

**Done when** comparison fixtures cover each command, including malformed tables, stale snapshots, missing evidence and pruning confined to the fixture.

## 5. Port Git and agent hooks

Port staged and ship checks, Git guards and Claude hooks. Measure subprocess counts as ticket history grows. Reuse Git results only within a consistent snapshot. Preserve existing hook-manager integrations and the [hook merge approval process](adr/0003-guards-as-git-hooks.md).

Test project setup with a local release fixture. Verify offline operation, a missing or corrupt cache, a global upgrade with two differently pinned projects, and a machine without Node.js or the skill. Preserve existing hook files until setup succeeds.

**Done when** the installed hooks enforce the same decisions for humans and agents, block invalid caches with a repair command and leave unrelated hooks intact.

## 6. Port capabilities and installation

- Cover API contracts, boundaries, design assets, document snapshots, i18n, real API scheduling and requests, related tests and scoped type checks. Keep each optional. Use a local HTTP fixture for approval, redaction and error cases.
- Port onboarding and install plans. Keep dry runs free of installation writes. Test fresh Git installs without Node.js, explicit npx installs, upgrades from each provider, existing user and project installations, ambiguous ownership and failed updates. Verify discovery for each supported agent.
- Update PowerShell and shell installers, README, phase commands, reference files and templates together. Preserve legacy entry points during migration and keep agent instructions matched to the installed release.

**Done when** a backend fixture can complete setup and run core checks without Node.js, and a frontend fixture can still run its own Node and Playwright commands. Repeated setup must leave a single active copy of each companion.

## 7. Release, benchmark and retire compatibility code

1. Build and test all six release targets in [ADR 0008](adr/0008-distribute-dt-and-cache-project-hooks.md). Verify archive contents, executable permissions, SHA-256, clean install, offline hooks and recovery from a bad download before publication.
2. On the same host and fixtures, measure JS and release-mode Rust startup, commit-msg, start-run, transition-state and check-ship. Report median and p95 over repeated runs, separate cold and warm runs, and include Git invocation counts. Compare small and long ticket histories. Investigate regressions before switching defaults.
3. Exercise an upgrade and rollback in both backend and frontend fixtures. Publish the migration instructions and supported version range. Retire JS entry points only after parity, migration and rollback checks pass and the compatibility period has ended. Keep optional npx support.

**Rollback** Keep the previous verified executable and matching skill revision available. Restore the prior project pin, checksums and hook launchers together if an upgrade fails. Preserve ticket changes. If state compatibility fails, stop writes and reconcile the latest state against the pre-upgrade copy before resuming. Never blindly restore an older ticket over later work.
