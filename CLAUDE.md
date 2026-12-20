@AGENTS.md

Convention theo phạm vi ở `.claude/rules/`; bản đồ chung tại [code conventions](docs/canonical/conventions/code-conventions.md).

Phiên tương tác dùng `/storefront-workflow <ticket hoặc câu hỏi>` để làm rõ domain, viết spec hoặc đánh giá runner. [Runner](docs/agents/runner.md#chọn-skill-và-provenance) giải thích chọn skill; [UI workflow](docs/agents/ui-workflow.md) áp dụng khi sửa visual.

[Tracker](docs/agents/issue-tracker.md) giữ schema/status/report và ngoại lệ Wayfinder; [index](docs/supporting/plan/README.md) chỉ điều hướng. Storefront là app duy nhất ở root, không còn apps/admin hoặc apps/cms. Đọc glossary nếu có và tài liệu owner theo chủ đề; [architecture](docs/canonical/architecture/README.md) giữ hiện trạng.

<!-- delivering-tickets:start -->

## Ticket delivery

- To deliver or resume a ticket, use the `delivering-tickets` skill: `/delivering-tickets <KEY>`.
- Config: `delivery.config.json`. Ticket state: `.delivery/<key>/state.json`. Ticket docs: `.delivery/tickets/<KEY>/`. Evidence: `evidence/<KEY>/`. Project lessons: `docs/supporting/delivery/gotchas/`.
- Never edit `state.json` by hand: phase changes go through the skill's `transition-state` command, other fields through `set-state`.
- The skill's adapter for this agent: `reference/agents/claude.md` inside the skill folder.

<!-- delivering-tickets:end -->
