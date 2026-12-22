# GitHub Copilot Instructions

Follow the storefront repository contract in [`AGENTS.md`](../AGENTS.md). [`CLAUDE.md`](../CLAUDE.md) delegates to it; do not replace the existing product, API-boundary, localization, or UI guidance with instructions from another repository.

Use the owner documentation linked by `AGENTS.md`: `docs/agents/runner.md` and `docs/agents/issue-tracker.md` for task flow, `docs/canonical/conventions/code-conventions.md` for code conventions, `docs/agents/ui-workflow.md` and `DESIGN.md` for UI work, and `docs/canonical/architecture/api-integration.md` for API integration. Check that a path exists before relying on it.

Project skills exposed to Copilot are under `.github/skills/`; their canonical sources are in `.agents/skills/`. Follow the synchronization policy in `AGENTS.md` when editing a skill. Use the existing pnpm scripts and Vitest 4.x setup; do not call backend APIs outside `src/shared/api` or treat frontend guards as server authorization.

<!-- delivering-tickets:start -->

## Ticket delivery

- To deliver or resume a ticket, use the project skill `storefront-delivery-ticket` (`.github/skills/storefront-delivery-ticket/`, a copy of `.agents/skills/storefront-delivery-ticket/`): "Use the /storefront-delivery-ticket skill for <KEY>". It runs the vendored `delivering-tickets` skill (`.agents/skills/delivering-tickets/`, pinned in `skills-lock.json`) with the storefront's rules on top; do not use a global `delivering-tickets` for a ticket here.
- Config: `delivery.config.json`. Ticket state: `.delivery/<key>/state.json`. Ticket docs: `.delivery/tickets/<KEY>/`. Evidence: `evidence/<KEY>/`. Project lessons: `docs/supporting/delivery/gotchas/`.
- Never edit `state.json` by hand: phase changes go through `dt transition-state`, other fields through `dt set-state`; `dt start-run` prints the `dt` path to use.
- The base skill's adapter for this agent: `reference/agents/copilot.md` inside `.agents/skills/delivering-tickets/`.

<!-- delivering-tickets:end -->
