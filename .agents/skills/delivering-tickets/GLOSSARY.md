# delivering-tickets

The language of delivering one ticket end to end, from its source through a pushed commit, in any project and with any coding agent. Every term below stays in English in output written in another language.

## Ticket and its sources

**Ticket**:
One unit of requested work, identified by a key, that this flow delivers from spec to push.
_Avoid_: task, issue, story (as the generic name)

**Ticket key**:
The identifier of a ticket as its tracker writes it (`PROJ-123`, `#45`, or a slug for a markdown ticket).
_Avoid_: ticket id, number

**Ticket source**:
Any document the ticket's requirements come from: the ticket itself, its sub-tasks, a linked spec page, an API contract.
_Avoid_: requirement doc, input

**Snapshot**:
A saved copy of one ticket source at the version the flow accepted.
_Avoid_: cache, backup

**AC**:
One acceptance criterion of the ticket, the unit that tests and evidence are traced to.
_Avoid_: requirement, rule, criterion

## Flow

**Phase**:
One named step of the flow (spec, plan, code, test-real, verify, review, ship, publish, respec, blocked; legacy done) with its own instructions and exit criterion.
_Avoid_: stage, step

**Mode**:
The weight of process applied to a ticket: **lite** (one slice, plan inside the spec) or **full** (separate plan, several slices).
_Avoid_: size, track

**Slice**:
A thin, independently green piece of the ticket's implementation covering one or more ACs.
_Avoid_: chunk, subtask, part

**Gate**:
A decision on the plan (G1), source changes (GΔ) or shipping (G2). See [gate criteria](SKILL.md#gates).
_Avoid_: checkpoint, approval step

**Check**:
A script that goes green or red without a human decision.
_Avoid_: gate (for scripts), validation

**Respec**:
The phase that takes in a changed ticket source and decides which ACs, slices and phases reopen.
_Avoid_: re-plan, rework

**Delta**:
The set of ACs, files and tests a respec reopens.
_Avoid_: diff, changeset

**Blocker**:
An external dependency that stops an AC, recorded with a recheck command and the phase to resume.
_Avoid_: impediment, issue

**Needs user**:
A decision outside a gate that only the user can make; the flow stops and asks at once.
_Avoid_: question, escalation

**Clear point**:
A moment where every decision is saved, so the session's context can be cleared and the flow resumed.
_Avoid_: save point, checkpoint

**Integration branch**:
The one branch the flow commits the ticket to.
_Avoid_: feature branch, target branch

## Project fit

**Project overlay**:
The project's own rules on top of the flow, in one file the flow reads in every phase; where the two differ, the overlay wins.
_Avoid_: fork, project copy of the skill

**Capability**:
An optional module of the flow (i18n, e2e, real-api, …) that is on only when the project has what it needs.
_Avoid_: plugin, feature, extension

**Onboarding**:
The first run in a project, which scans what the project already has and decides what to reuse, adapt or create.
_Avoid_: setup, init, install

**Update**:
Moving an installed copy of the skill to a newer release. It never changes what a project's hooks run.
_Avoid_: upgrade, sync, pull

**Upgrade**:
A project's deliberate move of the `dt` version its hooks pin, committed like any other change.
_Avoid_: update

**Project script**:
A command the project already owns that takes the place of the flow's own check for one step.
_Avoid_: custom script, override

**Guard**:
A rule enforced at the moment of action (commit, push, edit) that blocks a forbidden change.
_Avoid_: hook (for the rule itself), policy

**Companion skill**:
A skill from another collection that one phase invokes for its method (grilling, tdd, code-review, …).
_Avoid_: dependency skill, sub-skill

**Agent adapter**:
The mapping from the flow's neutral actions (ask the user, hand work to a sub-agent) to one coding agent's real tools.
_Avoid_: driver, integration

## Proof and learning

**Evidence**:
The proof that each AC holds: a text index, check logs, and screenshots or video when media evidence is on.
_Avoid_: artifacts, attachments

**Review gap**:
What the two-axis review could not settle in scope: an AC whose assertion stays unverified, a reported finding on an AC, behavior or safety, an axis run with reduced isolation or without part of its diff, a check not run. Listed in report section 4.6 and asked at G2 when it touches an AC, behavior or safety.
_Avoid_: open issue, gap (a spec-vs-design gap is a separate document)

**Ticket retro**:
The file each ticket writes from `templates/ticket-retro.md` when it is published, or at G2 for target review; path in `state.retroFile`.
_Avoid_: lessons learned, postmortem

**Batch**:
The tickets one request asked to deliver together, or added to it in the same session; their ticket retros share one folder.
_Avoid_: group, bundle

**Retro note**:
One line per published ticket in the retro queue: its main rework cause and a pointer to its ticket retro.
_Avoid_: lessons learned

**Retro**:
The periodic review of the ticket retros of several tickets that turns repeated mistakes into changes, split into project improvements and skill improvements.
_Avoid_: retrospective meeting, review

**Gotcha**:
A project-specific trap and its fix, kept in the project so the next ticket avoids it.
_Avoid_: tip, known issue
