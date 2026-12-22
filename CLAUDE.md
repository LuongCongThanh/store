@AGENTS.md

Convention theo phạm vi ở `.claude/rules/`; bản đồ chung tại [code conventions](docs/canonical/conventions/code-conventions.md).

Phiên tương tác dùng `/storefront-workflow <ticket hoặc câu hỏi>` để làm rõ domain, viết spec hoặc đánh giá runner. [Runner](docs/agents/runner.md#chọn-skill-và-provenance) giải thích chọn skill; [UI workflow](docs/agents/ui-workflow.md) áp dụng khi sửa visual.

[Tracker](docs/agents/issue-tracker.md) giữ schema/status/report và ngoại lệ Wayfinder; [index](docs/supporting/plan/README.md) chỉ điều hướng. Storefront là app duy nhất ở root, không còn apps/admin hoặc apps/cms. Đọc glossary nếu có và tài liệu owner theo chủ đề; [architecture](docs/canonical/architecture/README.md) giữ hiện trạng.

<!-- delivering-tickets:start -->

## Ticket delivery

- To deliver or resume a ticket, use the project skill `storefront-delivery-ticket` (`.claude/skills/storefront-delivery-ticket/`, a copy of `.agents/skills/storefront-delivery-ticket/`): `/storefront-delivery-ticket <KEY>`. It runs the vendored `delivering-tickets` skill (`.agents/skills/delivering-tickets/`, pinned in `skills-lock.json`) with the storefront's rules on top; do not use a global `/delivering-tickets` for a ticket here.
- Config: `delivery.config.json`. Ticket state: `.delivery/<key>/state.json`. Ticket docs: `.delivery/tickets/<KEY>/`. Evidence: `evidence/<KEY>/`. Project lessons: `docs/supporting/delivery/gotchas/`.
- Never edit `state.json` by hand: phase changes go through `dt transition-state`, other fields through `dt set-state`; `dt start-run` prints the `dt` path to use.
- The base skill's adapter for this agent: `reference/agents/claude.md` inside `.agents/skills/delivering-tickets/`.

<!-- delivering-tickets:end -->
