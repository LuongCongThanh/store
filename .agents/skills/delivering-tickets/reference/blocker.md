# Blocker (external dependency)

Read when a test or probe shows that something outside this project stops an AC: a defect in another service, data the project cannot create, another team's unfinished work, an unavailable environment.

Use `blocked` for an AC wait during spec, plan, code, test-real, verify or review. At G1 or G2, keep the gate open and record the pending decision in `next`. For a commit obstacle stay in ship or follow [Repair](pr-ci.md#repair) for changed inputs. For provider waits use [Monitor](pr-ci.md#monitor).

**Proved only by a release.** An AC that only a deploy or production data can prove, with capability `real-api` off, is planned as two parts: a check the project can run now (a unit test, or a test that the runbook or script holds the step) as its test-table row, and the release proof as a blocker with decision `continue`. Each AC left open needs its own `state.blocked` item; `check-report` fails an open AC without one.

1. Keep the test as strict as the AC.
2. Write the request from `templates/external-request.md` into report section 3 *External requests*, in the language its readers use.
3. Use **continue** for independent work while a dependency is unavailable. Ask only when the blocker requires a material scope decision or access. A WIP commit requires an explicit request. A sub-agent returns the blocker's other fields under *Needs user* and stops here; the main session asks.
4. Store the answer in spec section 5 (`spec-decision`) and the complete blocker in `state.blocked` (`reference/state.md` → `blocked[]`), `decision` = the answer (`wait | continue | wip-commit`). Then:

| Answer | Then |
| --- | --- |
| **wait** (resumable AC phase) | `<dt> transition-state --key <KEY> --to blocked --next "recheck blockers" --reason "user chose wait"`, stop. |
| **continue** | Go on through verify, review and G2 with the AC open; ship carries it as open. |
| **WIP commit** | Stage and commit now per `phases/6-ship.md` steps 2–4 with a commit note containing `WIP`; then verify what the environment allows, and go `--to review --next "review WIP with blocker" --reason "user chose WIP commit"`. |
