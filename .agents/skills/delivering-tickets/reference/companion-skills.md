# Companion skills

Use only the companions needed for the current step. Resolve each as described in [runtime](runtime.md). The table drives installation inventory. [The lock](../config/companions.lock.json) records the source revision and SHA-256 of each `SKILL.md` with LF line endings.

| Skill | Phase | Use |
| --- | --- | --- |
| `grilling` | 1 spec, 1-bug, respec | open questions only, after the sources and default answers |
| `domain-modeling` | 1 spec | new terms → project glossary; long-lived decision → ADR proposal |
| `research` | 1 spec | facts the ticket sources cannot give (library, standard, external API) |
| `diagnosing-bugs` | 1-bug, 3 code (bug), test-real | red loop, root cause; fix phases in phase 3 |
| `codebase-design` | 2 plan | a new module, shared component or interface |
| `prototype` | 2 plan | throwaway UI when G1 picks it |
| `tdd` | 3 code | tests first at the G1-approved seams |
| `code-review` | 5 review | Standards and Spec axes |
| `pr` | 7 publish | PR body when creating or updating the ticket PR |
| `retro` | retro | the improvement categories and where each fix belongs (check over rule, review over implementation). User-invoked only (`disable-model-invocation`): read its `SKILL.md` and apply it, never wait for the user to run it |
| `writing-for-agents` | retro | edits to skills, rules and agent instruction files |
| `setup-matt-pocock-skills` | onboarding | once per repo, when the repo has never run it |

The glossary those skills call `GLOSSARY.md` is the project's `glossaryPath`.

## Resolution failures

`<dt> companion --agent <host>` lists name availability only. Adding `--name <name>` selects one matching file across direct and plugin copies. Claude can also read a matching file directly from the shared `.agents/skills` directory. Duplicate installations can coexist. Use the returned path even when a different version is registered as a tool.

- `UNVERIFIED` → verify the host and skill roots, including `companions.roots` in project config.
- `MISSING` → show the installation plan from `<dt> install --companions`. Apply only with user approval and resolve again.
- `DRIFT` → the installed text differs from the lock. Report the name and expected revision. Prefer an isolated copy of that revision under a configured root. Preserve existing installs and lock entries.

If unresolved, pause only the dependent step and record it in `next` when state exists. A new upstream revision requires review of the changed instructions and a deliberate lock update. The installer manages the collection independently of this check.

## New skills

After an update, `<dt> install --companions` lists skills in the collection that are neither in the table above nor under *Reviewed, not used* (`NEW IN COLLECTION …`). For each, propose the phase where it fits and why. Approved → add it to the table; rejected → add it to *Reviewed, not used* with the date, so it is not proposed again. Either way a skill change: CHANGELOG entry.

## Reviewed, not used

In the collection when this skill was designed (2026-12-14), not part of the flow: `ask-matt`, `chief-of-staff`, `claude-handoff`, `git-guardrails-claude-code`, `grill-me`, `grill-with-docs`, `handoff`, `implement`, `implement-spec`, `improve-codebase-architecture`, `loop-me`, `migrate-to-shoehorn`, `scaffold-exercises`, `setup-pre-commit`, `setup-ts-deep-modules`, `software-factory`, `teach`, `to-questionnaire`, `to-spec`, `to-tickets`, `triage`, `wait-what`, `wayfinder`, `wizard`, `writing-beats`, `writing-fragments`, `writing-shape`.
