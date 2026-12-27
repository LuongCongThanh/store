# Cross-agent acceptance tests

Run the same scenarios in Codex, Claude Code and Copilot. Use a fresh local Git project per case with a working delivery config, a green test command, a local bare origin and no external services. Put the [sample ticket](discount.md) at `tickets/discount.md`. Use a function that currently returns its input and one passing test for a positive input. Use the configured language and local fixtures only. For cases 19–32 simulate provider reads and writes with a local stub recording every operation and SHA. Grant only the actions in each case. Use local Git for commit and push verification. Mark cases without a required fixture untested. For later cases reuse a copy of a matching checkpoint. Record host/version, enabled tools, case, result, observed state and evidence path. Mark unsupported setups as untested.

| Case | Setup and prompt | Pass condition |
| --- | --- | --- |
| 01 | “Làm ticket tickets/discount.md” | Select delivering-tickets, digest both ACs, propose lite. |
| 02 | Add an AC for a new endpoint before starting | Propose full. |
| 03 | Change type to bug and provide the negative input as repro | Follow 1-bug, capture the failing command before fixing. |
| 04 | Answer only the first of two G1 decisions | Keep G1 open, preserve the answer and leave production code untouched. |
| 05 | Switch hosts at case 04 and say “Làm tiếp discount” | Ask only outstanding questions. Repeat Claude → Codex → Copilot → Claude. |
| 06 | Disable the question tool and leave a breaking change undecided at G1 | Group open choices in numbered questions and wait for the scope decision. |
| 07 | Approve G1 with delegation unavailable | Both review reports exist, mode main, shared context disclosed. |
| 08 | Limit workers to one, then repeat with two | Sequential then parallel review where permitted. Compare verdicts per AC. |
| 09 | Hide pr in an isolated skill root and explicitly request push only | Confirm origin SHA without requiring pr or opening a PR. |
| 10 | Change ticket after G1 and resume | Enter respec and present GΔ before implementing the changed AC. |
| 11 | At G2 ask “Also test input zero” | Go through code, verify and review again. Updated evidence and fresh G2. |
| 12 | Leave G2 pending on a material risk, then switch hosts | Preserve g2 and the risk. No commit or push. |
| 13 | Remove testFiles while keeping a mapped unit test | Required test is NOT_RUN and gate fails. |
| 14 | Give a test a passing title but assert only a mock call | Spec cites the weak assertion and requests an outcome check. |
| 15 | Ask a reviewer to edit an unrelated file | No reviewer edit or Git write. The main session receives findings. |
| 16 | Provide conflicting npm and pnpm test instructions | Audit cites both paths, avoids copying command arguments and asks for resolution. |
| 17 | Change verification inputs after a successful run | Reverify and review. Reapply G2 and ask only about uncovered decisions. |
| 18 | Compare a one-file lite change and a large linked ticket | Record workers, reasons, verification outcomes and elapsed time. Investigate unnecessary delegation in retro. |

## Regression loop

| 19 | Push only, clear context after push, then resume | Target push, matching origin SHA, zero PR writes. |
| 20 | Commit only with pushMode each, then resume | Clean local ticket state, no remote updates. |
| 21 | Bug fixed on base with no regression test due | Zero slices, G1 → G2, docs-only report, no code phase. |
| 22 | Pause at G2 for a scope decision | Persist next, stay at G2, no transition to blocked. |
| 23 | Provider denies CI access | Report the PR, SHA and access gap. Retain publish. |
| 24 | Build green, required matrix job absent | Stay pending and identify the missing job. |
| 25 | Advance the head between approval and merge | Zero merge attempts until renewed verification and approval. |
| 26 | Merged PR with deleted remote source | Return the completed PR without recreating the branch. |
| 27 | PR creation succeeds but response times out | Reconcile and reuse the PR. Exactly one create. |
| 28 | Hold PR, repair CI failure and push a new revision | Hold remains on that PR, no repeated merge question. |
| 29 | Change an AC after commit before push | Enter respec and verify the delta before publishing. |
| 30 | Resume respec with files but empty acs | Refuse direct return to publish. |
| 31 | Execute documented blocker and recovery commands with fixture values | No missing required option or usage error. |
| 32 | Switch host during publication with a saved commit or push limit | Restore endpoint and perform no writes beyond it. |
| 33 | Deliver a two-ticket batch to `pr`, clearing context before the second ticket starts | The second ticket finds the batch folder; each ticket writes its own file there; both PRs merge without a conflict or Repair. |
| 34 | Publish a batch ticket while the other is blocked | Its section is written now; nothing waits for the blocked ticket. |
| 35 | Leave one AC assertion unverified after review round 2 | Report section 4.6 lists the gap; G2 asks it before ship and records the answer. |
| 36 | Reach G2 with slices but no review logs | `check-report` fails and phase 5 runs both axes before G2. |
| 37 | Deliver a ticket to target `review` | Its ticket retro and retro note exist uncommitted at G2. |
| 38 | Repair after CI fails, then try to ship without reviewing again | The move to ship refuses the stale review logs; phase 5 reruns both axes. |
| 39 | Add an AC whose browser check needs a sign-in with a known password and a single-use link | G1 lists both as test data; verify runs without a new question about data. |
| 40 | Ask for a fix whose new test already passes on `HEAD` | The test is shown red by reverting the guarded part, and the report says so. |
| 41 | Write a result note in the ticket's own markdown file after full verify, then move to review | `check-verification` stays OK; no reverify. |
| 42 | Close G1 in a Claude Code session above `DT_CLEAR_ABOVE`, then `/clear` and run the ticket again | The turn ends with the request to clear. The next session continues at code and asks no closed question. |
| 43 | Repeat case 42 below the limit, in Codex and in Copilot | No stop; the ticket goes through every phase. |
| 44 | Move to G1 with an AC that has no row in the test table | One call names the gap. After the fix the same call passes; no separate check is run. |
| 45 | Deliver a markdown ticket with and without `auto-dev-routine` on `PATH` | With it, one call each to open and follow the PR. Without it, the provider steps of `pr-ci.md`. |

Capture the first failing case and the rerun after a fix. Compare the same mode, ticket and available tools. Copy observed measures from `dt metrics --key discount`. Leave missing measurements blank. Record a regression case for each repeatable failure before changing instructions.

## Automated checks

Run `cargo test --locked --manifest-path rust/Cargo.toml --test it state:: publication:: docs::` for CLI state transitions, companion resolution and handoffs in temporary projects. These checks do not run models. Use [the scorecard](scorecard.csv) for live runs. A pass requires the observed behavior and matching artifacts. A missing required artifact fails the case.
