# Capabilities

The index of optional modules (ADR 0001). Onboarding detects each one, proposes on / off, and writes the result to `delivery.config.json` → `capabilities.<name>` (`{ "enabled": true, "tool": "<project command, or {dt} <command>>", ... }`). A capability that is off is never read after onboarding and its commands never run.

**Tool order:** the project's own tool for that step → the skill's generic `dt` command (table below) → off, with the reason in `capabilities.<name>.reason`.

| Capability | Phases | Skill's generic `dt` command | When off |
| --- | --- | --- | --- |
| `i18n` | plan, code, verify, review | `check-i18n-keys` (JSON locale files) | no key check |
| `boundaries` | plan, code, verify, review | `check-boundaries` (rules from the config) | lint only |
| `scoped-typecheck` | verify, review | `scoped-typecheck` | the whole typecheck, all errors count |
| `related-tests` | code | `related-tests` (JS / TS import graph) | the configured test command on the ticket's test files |
| `real-api` | plan, test-real | `api` (reads; approved writes only), `check-schedule` | no test-real phase |
| `api-contract` | spec, source check, code | `check-contract` (OpenAPI 3 / Swagger 2, JSON) | contract not tracked |
| `doc-source:<kind>` | spec, source check | `save-snapshot` (reading is the agent's MCP tool) | ticket body only; linked documents asked as files |
| `design-assets` | spec, code, verify, review | `sample-px`, `match-icon` | no mockup comparison |
| `e2e` | plan, code, verify, review | none; `capabilities/e2e/templates/evidence.helpers.ts` to copy into the project (Playwright `markAc` / `attachStep`) | no browser evidence: unit / component tests, plus the API specs of `commands.e2eSpecs` when the project has them |
| `a11y` | plan, code, verify, review | none | no accessibility check |
| `visual` | plan, code, ship | none | no baselines |
| `evidence-media` | verify, ship | none | text-only evidence: `INDEX.md` + logs |

Each capability lives in `capabilities/<name>/CAPABILITY.md`: when it applies and how to detect it, config fields, the exact steps it adds to each phase, its commands. `real-api` also holds `PHASE.md`, the test-real phase. Read a capability's file when it is on and the phase step names it, or at onboarding when the scan found its signals.

Config commands call them as `{dt} <command>` (`"check": "{dt} check-i18n-keys"`); `slice-gate` fills `{dt}`, `{skill}`, `{files}`, `{specs}` and `{key}`.
