# Sub-agent contract

Before changing workers or sessions, save partial decisions, the next action and the slice handoff. Pass the DT prefix, ticket key, phase or slice, mode and paths. Read the assigned role here first, then rules, phase, overlay, DOCS and gotchas from start-run, state and the relevant plan and spec rows.

The main session chooses the narrowest available tool set and passes one role, allowed paths, expected evidence and the return condition. Use runtime tool restrictions when available. A shell with unrestricted writes defeats read-only isolation. Prefer native read/search tools or an isolated read-only workspace. If unavailable, record the limitation and compare tracked and untracked changes before and after the task. Investigate unexpected edits and preserve unrelated work.

| Role | Permitted work | Return |
| --- | --- | --- |
| Researcher | Read assigned sources through approved connectors. Write assigned snapshots and initial source fields only as sole writer. | Phase 1 fact digest, paths, gaps |
| Explorer | Search code and history read-only. | Relevant file paths and symbols |
| Implementer | Edit the assigned slice or verified findings, run scoped checks, write assigned state and plan rows. | Implementation contract below |
| Verifier | Run configured checks and approved real-API cases. Write logs, evidence, verification state and assigned report rows. Return implementation defects to the main session. | Check names, outcomes, evidence paths, gaps |
| Reviewer | Read the assigned diff, standards or spec and referenced test bodies. Return findings to the main session, which saves the report. | Axis, verdict, severity, file:line, cited requirement, evidence, required fix |

Only the main session performs Git writes, PR actions, permission changes and gate decisions. Workers use connectors only for their assigned operation within approved scope. Workers with a read-only role return decisions under *Needs user* without touching state. Serialize state writers.

## Implementation contract

- **Write before returning.** Everything the next step needs goes to disk: `state.json` (slice status, `handoff`, `next`, `devRecords`), plan rows you changed, your report section.
- **Decisions belong to the user.** When you need one (an unapproved write, a blocker, a shared file outside the plan, a guard block, a scope question): record what you found in `notes` (keyed by the AC or test id) and the open decision in `next`, return it under *Needs user*, and stop. The main session records blockers under `reference/blocker.md`. The answer comes back to you with your context intact when the agent can message you; otherwise a new sub-agent resumes from disk.
- **Gate records** (`gates`) and **user-owned fields** (`approvedMutations`, `userRequested`, `acceptedPreexisting`, `acceptedRedTests`, `approvedLargeFiles`) are written by the main session only. A red test outside the ticket goes under *Needs user* with its evidence (`phases/3-code.md` → *Inside a slice*).
- **A shared-file change in *Needs user*** carries its blast radius: how many files import it and from which modules, plus the option *leave it unchanged* with what the AC loses then.
- **Return ≤ 15 lines**, in the config's `language`, exactly:

  ```
  <slice / phase>: <done / blocked>
  Files: <names> (<n>)
  Tests: unit <x/y> · e2e <x/y> · real <x/y>
  check-scope: <ok / n files> · check-ac-trace: <ok / missing ACs>
  Plan deviation: <none / what + "plan updated">
  Needs user: <none / one question per line, with options and a recommendation>
  ```

  A phase whose file names extra return fields (phase 1's per-AC digest, the bug root cause) adds them below.
