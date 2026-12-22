# Session tools

At startup and after a tool becomes unavailable, use the tools exposed and permitted in this session. The adapter lists candidates for the host. Apply these rules to phase and companion instructions alike.

- **Questions** — first apply SKILL.md → *Gates*. For remaining decisions use an interactive question tool when available. Otherwise send numbered questions with a recommendation for each and wait on dependent actions. An unanswered, cancelled or preselected option stays open. Record partial answers before asking again. Only the main session asks or records gate decisions.
- **Delegation** — apply the delegation criteria in `SKILL.md` and check tool restrictions before dispatch. If only one is available, run independent tasks sequentially. If none are available, perform the same work in the main session, persist the same artifacts and print the clear point. Follow phase 5 for review isolation.
- **Continuation** — message the same worker when reachable. Otherwise verify ownership of open slices per `reference/resume.md` and resume from files. Check written artifacts before retrying an interrupted action.
- **Long commands** — use background execution when available and wait for the exit status. Otherwise run synchronously. Keep only sanitized summaries and failing blocks in ticket logs. A pending command stays pending.
- **Companions** — immediately before a step actually uses one, run `<dt> companion --name <name> --agent <host>` once per session per skill. Read and apply the exact `READ` path, including its relative references. Pass that path to workers. On failure follow `reference/companion-skills.md`. Onboarding uses the initial `<dt>` path.
- **Session identity** — use the same host for every command. When autodetection is ambiguous, set `DT_AGENT` for each command in this run. Use a stable non-secret `DT_SESSION_ID` for the session if the host exposes no native ID. Keep these overrides local to the run.
