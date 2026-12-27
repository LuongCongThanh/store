---
name: delivering-tickets
description: Deliver or resume Jira tickets, GitHub issues or Markdown tickets by key, URL or file (“làm PROJ-260”, “làm tiếp #45”). Also use for delivering-tickets onboarding and updates.
argument-hint: <ticket-url-or-key-or-file> [spec|plan|code|test-real|verify|review|ship|publish|done] [--lite|--full] [--onboard] | --onboard | --update
version: 0.7.0
---

# delivering-tickets

Follow the [delivery target](#delivery-target) through its last authorized action. Follow [Gates](#gates) for every decision. See [the glossary](GLOSSARY.md) for project terms.

`<skill>` is this directory. `<KEY>` is the ticket key (`PROJ-260`, `GH-45`, or the markdown file's slug). `<key>` is lowercase. Run commands from the project root.

Use `"<skill>/bin/dt"` as `<dt>` until `start-run` prints the `DT` prefix. In PowerShell use `& "<skill>/bin/dt.exe"`. If the binary is missing, follow [installation](README.md#cài-nhanh-bằng-một-lệnh).

## Update

`--update` instead of a ticket → run `"<skill>/bin/dt" update`, with `--project` when `<skill>` is inside the project. Show the user its output and stop: the new instructions load in a new session. It refuses → report the reason; the user decides what happens to their changes.

## Start of every run

1. Identify the host (`claude`, `codex` or `copilot`). Apply [runtime rules](reference/runtime.md) to questions, workers and companion lookup. For `--onboard` or a missing `delivery.config.json`, complete [onboarding](reference/onboarding.md) first. Without a ticket, finish after onboarding.
2. Run `<dt> start-run --key <KEY> --agent <host>` alone. If the host is unknown or incorrect, rerun with the correct host. Read each `READ` file once, including any new paths printed by later transitions. Resolve errors before phase work and repeat the failed check.
3. `NO STATE` → begin phase 1. Otherwise restore [pending work](reference/resume.md) on a fresh session, handoff or resume flag. Restore the delivery target before branch recovery, including on `BRANCH RED`. Check sources before acting on `next`. Treat a requested phase as a destination and follow the allowed transitions and gates.
4. Several tickets in one request, or added to it later in the session, form a [batch](GLOSSARY.md): set each one's `retroFile` per [ticket retro](phases/7-publish.md#ticket-retro) step 2 once its state exists.

## Delivery target

For a new delivery, set `deliveryTarget` from the requested endpoint and project or host limits. Default to `pr` for full delivery, including projects with the old `git.flow: "push"` default. Honor deliberate push-only rules and earlier phase stops. Record the basis in spec section 5.

| Target | Last authorized action |
| --- | --- |
| `review` | Present the G2 report and stay at G2 |
| `commit` | Finish the local ticket commit including tracked state |
| `push` | Confirm the ticket branch SHA on origin |
| `pr` | Create or update the PR, repair ticket failures and monitor CI to readiness |

On resume, use the saved limit. For legacy state, recover explicit limits from the request, project and saved decisions before applying the default. A new instruction can change the target within host and project limits. Persist changes with `<dt> set-state --key <KEY> --set deliveryTarget=<target>` before acting. While monitoring a published revision, keep decisions in the session handoff until a tracked write is authorized. A reached endpoint stays complete on resume. Merge always requires its own decision.

## Loop

```text
spec → plan → G1 → code → [test-real] → verify → review → G2 → ship → publish → pushed → pr-open → ci-running → ready-to-merge → merge decision
```

- A review fix stays in review for fresh checks and evidence. Work added at G2 or stale inputs before commit reopen code and require fresh G2.
- A changed source enters [respec](phases/respec.md). G1 covers changes before plan approval. Later changes go through GΔ. Use [blocker handling](reference/blocker.md) for an external dependency blocking an AC. Pending gate decisions stay at their gate. Provider waits follow [Monitor](reference/pr-ci.md#monitor).
- A bug requiring neither code changes nor a regression test follows the [G1 routing](phases/2-plan.md#g1-routing).

`test-real` exists only when the `real-api` capability is on (`capabilities/real-api/PHASE.md`).

| Phase | Output |
| --- | --- |
| spec | `<KEY>-spec.md` |
| respec | revised plan for G1 or impact map for GΔ |
| plan | `<KEY>-plan.md` (lite: spec section 6), slices, G1 |
| code | every slice green |
| test-real | real-API tests green or blocker |
| verify | `verification.json`, full gate summary and `evidence/<KEY>/` |
| review | findings fixed or reported, G2 |
| ship | the ticket commit |
| publish | ticket retro, push, [PR and CI](reference/pr-ci.md), final report and merge decision |


## Mode

**lite** when all hold: ≤ 3 ACs; no new screen, route, user flow or endpoint; no data migration; no permanent write on a shared environment. Otherwise **full**. `--lite` / `--full` overrides. Phase 1 proposes the mode; G1 confirms it. Lite uses one slice, a spec with the plan in section 6 and a report. Gates and review still apply.

## Capabilities

Optional modules listed in `reference/capabilities.md`, switched on in `delivery.config.json` → `capabilities` at onboarding. A phase step that names a capability runs only when it is on; the file of one that is off stays unread.

## State

`.delivery/<key>/state.json`, committed with the ticket (schema: `reference/state.md`; read it in phase 1 and whenever you write a field for the first time).

After phase 1 creates the state, every phase change goes through `<dt> transition-state --key <KEY> --to <phase> --next "<one action>" --reason "<criterion met / gate>"`. It checks the phase it leaves and prints what is red. `--set` / `--push` save fields in the same call; `set-state` does between transitions. A new commit for this review cycle is required to enter `publish`. [Publication status](reference/pr-ci.md) lives in Git metadata so polling never changes the tested commit. Treat legacy `done` as `publish` pending provider reconciliation.

**Clear points** (the phase files say where): state and docs hold every decision. After `CLEAR NOW` from `dt`, end the turn with that request in the user's language, e.g. `Đã lưu state (<phase>/<slice>). Hãy /clear rồi chạy lại delivering-tickets <KEY>.` Otherwise keep working.

## Source check

For existing state, check each `state.sources` version before resuming and immediately before commit. Follow [source-specific checks](reference/source-check.md) for metadata, file hashes and unavailable tools.

- Changed → save `respecFrom` with `<dt> set-state --key <KEY> --set respecFrom=<current phase>`, then run `<dt> transition-state --key <KEY> --to respec --next "fetch and diff changed sources" --reason "source version changed"`. Already in respec → keep `respecFrom` and incorporate the latest version.
- Same → continue silently.

## Gates

A gate records a decision. A check verifies evidence. The main session applies these rules on first run and resume, including requests from workers and companions. Honor explicit review stops, narrower requests, host restrictions and project rules. Apply the [delivery target](#delivery-target) before each write.

1. Resolve routine choices from the user's instructions, saved decisions, project conventions and phase defaults. Record the source in spec section 5 with `spec-decision`. Summarize the phase's gate items as a progress update and continue when the criteria below hold. Treat phase requests for confirmation as subject to these rules.
2. **G1** closes automatically when the plan checks pass, the scope matches the ACs and all material questions are settled. Use `one-commit` unless directed otherwise. Include compatible shared-file edits required by the ACs after checking consumers. Ask about breaking changes, new lasting policy, shared-environment mutations and exceptions outside existing authority. Record only authorized mutations.
3. **GΔ** closes automatically for source changes that leave requirements, decisions, scope and side effects unchanged. For material changes, reuse explicit instructions covering the delta or ask about the uncovered impact before implementation.
4. **G2** closes when the applicable review, evidence and ship checks pass and the planned actions fit the delivery request. Code ships only after the [two-axis review](phases/5-review.md) is reported in section 4; the move to ship runs `check-report`. Each open [review gap](GLOSSARY.md) that touches an AC, behavior or safety is a *needs user* question at G2; record the answer in section 4.6 before ship. Use a non-protected ticket branch. Separate ticket-status updates need their own authority. A push mode sets timing only. Fix in-scope failures first. Surface unresolved risks, open ACs and missing permissions together. Apply the same scope limits to short G2 and resumed writes.
5. Use the phase's normal transitions. In `--reason` distinguish automatic decisions from user instructions and cite the basis. Re-evaluate after changes. Reuse a decision only while its scope and conditions still hold.
6. **Merge** requires an explicit yes for the current PR and verified revision. Ask once when [ready](reference/pr-ci.md#merge-decision). Respect a recorded hold until the user reopens the decision. Only explicit approval authorizes merge.

**Needs user** means an unresolved decision affecting behavior, scope, safety or permission. Group related items with recommendations using the runtime question rule. Save partial answers and continue independent work. Wait only on the affected action. Escalate technical blockers only after safe in-scope recovery fails.

## Delegation

The main session owns gates, respec, ticket documents, ship and publication. Delegate independent work when the host permits it and isolation or parallelism helps. Keep small sequential tasks local. Before delegation follow [roles and handoff](reference/sub-agent.md). Apply the same evidence requirements locally, including both review axes for implementation changes.
