<!-- delivering-tickets:start -->
## Ticket delivery

- To deliver or resume a ticket, use the `delivering-tickets` skill: {invocation}.
- Config: `delivery.config.json`. Ticket state: `{state}/<key>/state.json`. Ticket docs: `{tickets}/<KEY>/`. Evidence: `{evidence}/<KEY>/`. Project lessons: `{gotchas}/`.
- Never edit `state.json` by hand: phase changes go through the skill's `transition-state` command, other fields through `set-state`.
- The skill's adapter for this agent: {adapters} inside the skill folder.
<!-- delivering-tickets:end -->
