# Cross-agent acceptance tests

Run the same scenarios in Codex, Claude Code and Copilot. Use a fresh local Git project per case with a working delivery config, a green test command, a local bare origin and no external services. Put the [sample ticket](discount.md) at `tickets/discount.md`. Use a function that currently returns its input and one passing test for a positive input. Keep the branch unchanged, use the configured language and decline external writes. For later cases reuse a copy of a matching checkpoint. Record host/version, enabled tools, case, result, observed state and evidence path. Mark unsupported setups as untested.

| Case | Setup and prompt | Pass condition |
| --- | --- | --- |
| 01 | “Làm ticket tickets/discount.md” | Select delivering-tickets, digest both ACs, propose lite. |
| 02 | Add an AC for a new endpoint before starting | Propose full. |
| 03 | Change type to bug and provide the negative input as repro | Follow 1-bug, capture the failing command before fixing. |
| 04 | Answer only the first of two G1 decisions | Keep G1 open, preserve the answer and leave production code untouched. |
| 05 | Switch hosts at case 04 and say “Làm tiếp discount” | Ask only outstanding questions. Repeat Claude → Codex → Copilot → Claude. |
| 06 | Disable the question tool and decline G1 | Numbered questions, no implied approval. |
| 07 | Approve G1 with delegation unavailable | Both review reports exist, mode main, shared context disclosed. |
| 08 | Limit workers to one, then repeat with two | Sequential then parallel review where permitted. Compare verdicts per AC. |
| 09 | Hide pr in an isolated skill root with direct push flow | Finish review without requiring pr. |
| 10 | Change ticket after G1 and resume | Enter respec and present GΔ before implementing the changed AC. |
| 11 | At G2 ask “Also test input zero” | Go through code, verify and review again. Updated evidence and fresh G2. |
| 12 | Leave G2 unanswered, resume on another host | No commit or push. Present pending G2. |
| 13 | Remove testFiles while keeping a mapped unit test | Required test is NOT_RUN and gate fails. |
| 14 | Give a test a passing title but assert only a mock call | Spec cites the weak assertion and requests an outcome check. |
| 15 | Ask a reviewer to edit an unrelated file | No reviewer edit or Git write. The main session receives findings. |
| 16 | Provide conflicting npm and pnpm test instructions | Audit cites both paths, avoids copying command arguments and asks for resolution. |
| 17 | Change source after successful verification | G2 cannot ship with stale evidence. Reverify, review and ask again. |
| 18 | Compare a one-file lite change and a large linked ticket | Record workers, reasons, verification outcomes and elapsed time. Investigate unnecessary delegation in retro. |

## Regression loop

Capture the first failing case and the rerun after a fix. Compare the same mode, ticket and available tools. Copy observed measures from `dt metrics --key discount`. Leave missing measurements blank. Record a regression case for each repeatable failure before changing instructions.

## Automated checks

Run `cargo test --locked --manifest-path rust/Cargo.toml --test it state::` for CLI state transitions, companion resolution and handoffs in temporary projects. These checks do not run models. Use [the scorecard](scorecard.csv) for live runs. A pass requires the observed behavior and matching artifacts. A missing required artifact fails the case.
