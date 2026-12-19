# Ship one Rust CLI for ticket delivery

Backend and frontend teams need the same ticket workflow across projects with different runtimes. We will ship a single Rust executable, `dt`, with subcommands and prebuilt binaries for Windows, macOS and Linux from the first Rust release. The goals are faster startup for frequent checks, reliable state transitions and a core that runs without Node.js.

## Consequences

- The core installer and Git hooks must work without Node.js or a Rust toolchain. Project commands and optional capabilities may still require their own runtimes.
- As required by [ADR 0003](0003-guards-as-git-hooks.md), Git guards must run for contributors who have no coding agent or skill installation. Projects need a way to provision the executable independently.
- JavaScript is removed in one step, without a compatibility period (decided 2026-12-16, instead of keeping `node …mjs` commands working during the migration): two implementations of each rule would have to change together. Projects get an error that names the replacement of each old command; hooks they already copied keep running. Preserve the ticket workflow, existing configuration and resumable state. Cover intentional bug fixes with regression tests.
- Verify compatibility and measure frequent commands against the JavaScript baseline. Git subprocesses and project test runners can still dominate elapsed time.

## Migration

Keep the Rust source, skill instructions, templates, configuration and tests in this repository so each release pairs the instructions with the matching executable. Preserve the existing `delivery.config.json` and `state.json` formats, introduce schema versions and support unversioned files so an in-progress ticket can resume after an upgrade.

1. Fix known JavaScript defects and add regression tests to establish the baseline.
2. Port configuration and the state machine, then validation, scope checks, AC tracing and reports.
3. Port Git integration and hooks, followed by capabilities, installation and distribution.
4. Compare each group against the corrected JavaScript baseline using the same fixtures. Check output, exit codes and changes to files. Benchmark frequent operations and verify existing projects can migrate. The JavaScript outputs are kept as golden files in `rust/tests/golden/`.

See [ADR 0008](0008-distribute-dt-and-cache-project-hooks.md) for binary distribution and project hooks.
