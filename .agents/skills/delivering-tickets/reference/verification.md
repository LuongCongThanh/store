# Verification by change

Use at onboarding, when planning tests, and at verify. Match the changed paths and behavior to the checks below. Confirm actual project commands during onboarding. Put additional required steps in `gate.verification` and record any manual evidence in the report.

| Change | Evidence to consider |
| --- | --- |
| Logic | Focused unit or integration tests |
| Component or user flow | Component assertions, E2E, visual evidence |
| Endpoint, DTO, public type | Contract checks, typecheck, consumer tests |
| Schema or migration | Isolated migration validation |
| Auth or permissions | Positive and denied access regression tests |
| Dependency | Build and compatibility checks |
| Skill, hook, config or docs | Config validation, consistency and link checks |

## Path rules

Each matching Rust regex on a repository-relative path requires the named gate step at final, verify, review rounds and retro. Rules include deleted paths. Use `tests`, `e2e`, `lint`, `typecheck`, `cap:<name>` or `script:<name>`. A rule checks for an existing step. Configure its safe command separately using the project's commands, enabled capability or project script. Required project scripts run at their configured phase even outside matching paths. A matching `script:<name>` rule also runs an optional project script (`required: false`), so a script needed only for some paths runs only when they change. Keep destructive scripts reference-only: a rule naming one stays `NOT_RUN`.

```json
{
  "gate": {
    "verification": [
      {"pattern": "\\.tsx?$", "check": "typecheck"},
      {"pattern": "^src/auth/", "check": "tests"},
      {"pattern": "^db/migrations/", "check": "script:migration-check"}
    ]
  }
}
```

## Read the result

1. For a long gate, preview `<dt> verification-plan --key <KEY>` with the same `--specs`. It lists the steps without running them. Otherwise the gate itself names a missing required command as `NOT_RUN`.
2. Run [phase 4](../phases/4-verify.md) without `--files`. Full verify always runs AC trace, including real API coverage where configured. With `--files` the summary goes to `logs/gate/verify-partial/` and leaves the full record intact.
3. Inspect `verification.json` beside state and `logs/gate/verify/summary.md`. For each check the record includes its name, status, `required` flag, exit code when available, duration, reason and summary path. Link the summary in the report. Keep credentials and raw commands out of the record.

| Record status | Meaning and action |
| --- | --- |
| `PASS` | The check succeeded. Confirm the assertion actually proves the AC during review. |
| `FAIL` | Fix the failure and rerun. For an accepted pre-existing failure apply the approved exclusion first. |
| `NOT_RUN` | Read the reason. A required check blocks approval, including an empty selection by the bundled related-test runner. Report optional skips with reasons. |
| `N/A` | No test applied to the selection. Check the plan for missing coverage. |

## Freshness and recovery

For tickets with slices or a verification record, `transition-state` checks this at `verify → review`, `review → g2`, `g2 → ship` and `ship → publish`. Run `<dt> check-verification --key <KEY>` yourself only after an edit in between. A docs-only bug without slices or a record can use short G2.

The check requires a passing AC trace, acceptable step results and a matching summary hash. It compares the config and changed inputs outside the ticket’s docs, state and evidence directories, its own ticket file, the retro queue and the ticket retros. Check ticket source versions separately per [source checks](source-check.md).

- Missing record, including a ticket from an older version → run full verify.
- Missing or changed summary, incomplete checks or `STALE` → resolve the cause and rerun full verify. Refresh affected evidence and review the current diff before G2.
- Already at G2 or ship → follow [resume by phase](resume.md#then-by-phase). If a safe check is unavailable, raise the gap with the user.
