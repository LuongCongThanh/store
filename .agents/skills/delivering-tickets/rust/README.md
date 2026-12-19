# dt developer guide

`dt` is everything the skill executes: ticket state, checks, evidence, capabilities, hooks and installation. `dt --help` lists the commands. One executable, no Node.js; Git is required, and `curl` for HTTP.

## Check a change

From the repository root, with stable Rust and Git:

```sh
cargo fmt --manifest-path rust/Cargo.toml --check
cargo clippy --locked --manifest-path rust/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path rust/Cargo.toml
```

To try the change in the skill, put the build in `bin/` (git-ignored; the skill never reads `rust/target/`):

```sh
cargo build --locked --release --manifest-path rust/Cargo.toml
mkdir -p bin && cp rust/target/release/dt bin/    # Windows: dt.exe
rm -f bin/SHA256SUMS                              # it describes a release, not this build
```

Copy again after each rebuild: between releases the version does not change, so `start-run` cannot see that the binary is old.

## Where things are

| Files in `src/` | Hold |
| --- | --- |
| `lib.rs` | the command table (name, arguments, options), argument parsing, dispatch |
| `config.rs`, `project.rs`, `state.rs`, `workflow.rs`, `start.rs`, `gate.rs` | config and schema, project and git access, ticket state, phases, resume, slice checks |
| `verification.rs`, `metrics.rs` | Full verification inputs, evidence freshness and observed ticket metrics |
| `docs.rs`, `trace.rs`, `design.rs`, `report.rs`, `scope.rs`, `staged.rs`, `ship.rs`, `evidence.rs`, `fingerprint.rs`, `decision.rs` | reading ticket documents, and one check or writer each |
| `capabilities/` | one module per capability command |
| `hooks.rs`, `install_hooks.rs`, `pin.rs` | the hooks, their installation, the pinned version and its cache |
| `install.rs`, `update.rs`, `onboard.rs`, `agent.rs` | skill and companion installation, the move to a new release, onboarding, agent detection |
| `shell.rs`, `http.rs`, `imports.rs` | project commands with a time limit, HTTP through `curl`, import specifiers |

A new command is a row in `COMMANDS`, a `match` arm, and tests. Exit codes: 0 success, 1 a failed check or refused change, 2 wrong usage or unreadable input, 3 an `api` write that G1 did not approve.

## Tests

Unit tests sit beside pure logic. `tests/it/` runs the real executable in throwaway projects whose path has spaces and accents, with a clean environment, fake agents, a local HTTP server and local git repositories; nothing reaches the network or your home folder.

`tests/golden/` records output, exit code and file changes per case. The cases that existed in JavaScript were recorded from it before it was removed, so they are the compatibility contract with older projects. `DT_BLESS=1 cargo test` rewrites them: review that diff, because every changed line is a change users see.

`tests/it/docs.rs` fails when a document names a `dt` command or option that does not exist, when a local link or heading anchor is broken, or when the versions in `SKILL.md` and `Cargo.toml` differ.

### Stricter than the JavaScript version

Always exit 2 with files unchanged:

| Input | JavaScript | Rust |
| --- | --- | --- |
| Unknown flag or extra positional argument | ignored | rejected |
| Ticket key with a path separator | used as a path | rejected |
| Unreadable JSON | stack trace, exit 1 | short diagnostic |
| Non-array `slices`, `blocked` or `commits` | stack trace or misread | rejected |
| `slice-gate` file name with `"`, `%` or `!` on Windows | passed to the shell | rejected |
| Evidence path outside the tree or through a symlink | followed | rejected |

`set-state` keeps number spelling (`1.0`, `1e3`), which JavaScript rewrote.

## Release

1. Set the same version in `SKILL.md` and `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and give `CHANGELOG.md` its heading.
2. Push the tag `v<version>`. [release.yml](../.github/workflows/release.yml) tests and builds each of the six targets on its own OS and CPU, then publishes `dt-<os>-<cpu>[.exe]` and `SHA256SUMS`. From then on `dt update` and the install scripts take this version.

Never replace the files of a published release: projects pin their checksums. Fix forward with a new version.
