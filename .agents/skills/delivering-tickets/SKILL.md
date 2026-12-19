---
name: delivering-tickets
description: Deliver or resume a Jira ticket, GitHub issue or Markdown ticket through push when the user asks to work on a key, URL or file (“làm ticket PROJ-260”, “làm tiếp #45”). Also use for delivering-tickets onboarding and updates.
argument-hint: <ticket-url-or-key-or-file> [spec|plan|code|test-real|verify|review|ship|done] [--lite|--full] [--onboard] | --onboard | --update
version: 0.5.0
---

# delivering-tickets

Continue from the saved action until a user decision, blocker or completion. See [the glossary](GLOSSARY.md) for project terms.

`<skill>` is this directory. `<KEY>` is the ticket key (`PROJ-260`, `GH-45`, or the markdown file's slug). `<key>` is lowercase. Run commands from the project root.

Use `"<skill>/bin/dt"` as `<dt>` until `start-run` prints the `DT` prefix. In PowerShell use `& "<skill>/bin/dt.exe"`. If the binary is missing, follow [installation](README.md#cài-nhanh-bằng-một-lệnh).

## Update

`--update` instead of a ticket → run `"<skill>/bin/dt" update`, with `--project` when `<skill>` is inside the project. Show the user its output and stop: the new instructions load in a new session. It refuses → report the reason; the user decides what happens to their changes.

## Start of every run

1. Identify the host (`claude`, `codex` or `copilot`). Apply [runtime rules](reference/runtime.md) to questions, workers and companion lookup. For `--onboard` or a missing `delivery.config.json`, complete [onboarding](reference/onboarding.md) first. Without a ticket, finish after onboarding.
2. Run `<dt> start-run --key <KEY> --agent <host>` alone. If the host is unknown or incorrect, rerun with the correct host. Read each `READ` file once, including any new paths printed by later transitions. Resolve errors before phase work and repeat the failed check.
3. `NO STATE` → begin phase 1. Otherwise restore [pending work](reference/resume.md) on a fresh session, handoff or resume flag. Check sources before acting on `next`. Treat a requested phase as a destination and follow the allowed transitions and gates.

## Loop

```text
spec → plan → G1 → code → [test-real] → verify → review → G2 → ship → done
```

- A review fix stays in review for fresh checks and evidence. Work added at G2 or stale inputs before commit reopen code and require fresh G2.
- A changed source enters [respec](phases/respec.md). G1 covers changes before plan approval. Later changes go through GΔ. A decision to wait follows [blocker handling](reference/blocker.md).
- A bug requiring neither code changes nor a regression test follows the [short G2 path](phases/1-bug.md).

`test-real` exists only when the `real-api` capability is on (`capabilities/real-api/PHASE.md`).

| Phase | Output |
| --- | --- |
| spec | `<KEY>-spec.md` |
| respec | revised plan for G1 or impact map for GΔ |
| plan | `<KEY>-plan.md` (lite: spec section 6), slices, ⛔G1 |
| code | every slice green |
| test-real | real-API tests green or blocker |
| verify | `verification.json`, full gate summary and `evidence/<KEY>/` |
| review | findings fixed or reported, ⛔G2 |
| ship | the ticket commit |
| done | retro note, pushed, final report |


## Mode

**lite** when all hold: ≤ 3 ACs; no new screen, route, user flow or endpoint; no data migration; no permanent write on a shared environment. Otherwise **full**. `--lite` / `--full` overrides. Phase 1 proposes the mode; G1 confirms it. Lite uses one slice, a spec with the plan in section 6 and a report. Gates and review still apply.

## Capabilities

Optional modules listed in `reference/capabilities.md`, switched on in `delivery.config.json` → `capabilities` at onboarding. A phase step that names a capability runs only when it is on; the file of one that is off stays unread.

## State

`.delivery/<key>/state.json`, committed with the ticket (schema: `reference/state.md`; read it in phase 1 and whenever you write a field for the first time).

After phase 1 creates the state, every phase change goes through `<dt> transition-state --key <KEY> --to <phase> --next "<one action>" --reason "<criterion met / gate>"`. Use `<dt> set-state` for other editable fields. The CLI checks allowed transitions, approvals and slice completion. Moving from ship to done requires a ticket commit.

**Clear points** (the phase files say where): make sure state and docs hold every decision, then print the clear-point line in the user's language, e.g. `Đã lưu state (<phase>/<slice>). Có thể clear context rồi chạy lại delivering-tickets <KEY> để tiếp tục.` Keep working unless the user interrupts.

## Source check

For existing state, check each `state.sources` version before resuming and immediately before commit. Follow [source-specific checks](reference/source-check.md) for metadata, file hashes and unavailable tools.

- Changed → save `respecFrom` with `<dt> set-state --key <KEY> --set respecFrom=<current phase>`, then run `<dt> transition-state --key <KEY> --to respec --next "fetch and diff changed sources" --reason "source version changed"`. Already in respec → keep `respecFrom` and incorporate the latest version.
- Same → continue silently.

## Gates

A **gate** is the user's decision (G1, GΔ, G2); a **check** is a command that goes green or red. Each gate's content is defined in the phase that runs it (G1: phase 2, GΔ: respec, G2: phase 5). A gate has two parts:

1. **Summary message**: everything the phase lists for the gate, as compact tables, with a recommendation on each open point.
2. **Decisions**: ask only unresolved points using the runtime question rule. Group related points, recommended option first.

Save partial answers in spec section 5 with `<dt> spec-decision`. A gate closes only when all open points are answered and the user explicitly approves the proposed action. Record the approval as directed by the phase.

**Needs user** is a decision only the user can make outside a gate: a write to a shared environment not on the approved list, a blocker, a guard block you cannot fix in scope, a shared file outside the plan, a red test outside the ticket, the gaps of a bug before diagnosis. A sub-agent returns it in its *Needs user* line and stops; the main session asks at once. These are the only stops outside a gate.

## Sub-agents

The main session owns gates, respec, ticket documents, ship and done. Delegate for independent judgment, restricted tools, noisy intermediate output or parallel work on independent inputs. Keep small, sequential tasks local. Phase 5 always runs both review axes.

| Work | Worker when useful |
| --- | --- |
| Raw sources, linked documents | Researcher |
| Code map | Read-only explorer |
| Diagnosis, implementation and verified fixes | One implementer per active slice or fix batch |
| test-real and verify | One verifier for both |
| Review | Phase 5 reviewers |

Before delegation apply [role permissions](reference/sub-agent.md). Main-session execution follows the same scope and evidence requirements.

- **Handoff**: persist the next action, partial decisions and slice handoff before changing workers or sessions.
- **Prompt = addresses**: the `DT` line, key, slice or phase, mode, and the paths to read (assigned role in `reference/sub-agent.md` first, then `reference/rules.md`, the phase file, the overlay, `DOCS` and gotchas lines `start-run` prints for the phase, `state.json`, the slice's plan and spec rows).
