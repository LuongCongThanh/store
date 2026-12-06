---
status: todo
blocked-by: []
pr:
kind: refactor
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: true
---

# `agent-run` đọc và ghi Ticket một file

Cross-repo blocked by: workspace#12

Work Item `P0-DOC-CONS-SF-RUN` trong Phase 0 của workspace (`docs/business-implementation/phases/phase-0.md`). Nguồn: ADR 0008 của workspace (`docs/adr/0008-document-types-and-one-file-tickets.md`): mỗi Ticket là một file `tasks/<trạng thái>/NN-slug.md` với các mục `## Yêu cầu`, `## Kế hoạch`, `## Kết quả`.

## Problem Statement

Storefront phải chuyển Ticket sang kiểu một file (Work Item `P0-DOC-CONS-SF`), nhưng pipeline `agent-run` coi một Ticket là một thư mục:

- `tasks.ts:46`, `checkout.ts:91`, `spec.ts:29`, `spec-file.ts`, `report.ts`: tìm Ticket và đọc/ghi frontmatter ở `<task>/spec.md`.
- `plan-step.ts:20-43`: planner ghi `<task>/plan.md`; run tiếp tục bỏ qua bước plan khi file này có sẵn (D43).
- `finish-step.ts:22, 76`, `retro-step.ts:38`, `handoff-step.ts:38`: ghi `spec.md`, `metric.md`, `report.md`, `handoff.md` trong thư mục Ticket.
- `prompts.ts`, `.claude/agents/{planner,implementer,reviewer}.md`, skill `plan-task`, `.claude/commands/implement-issue.md`, skill `storefront-workflow`: dặn agent đọc `spec.md`/`plan.md` và ghi `plan.md`/`report.md`.
- `.claude/agent-guard.json:28-36`: planner chỉ được ghi `{taskDir}/plan.md`, implementer được ghi thêm `{taskDir}/report.md`.
- `scripts/check-docs.ts:196-262`: kiểm mỗi thư mục Ticket có `spec.md`.

## Solution

Agent vẫn viết từng phần vào file làm việc riêng, ngoài `docs/`; runner ghép vào file Ticket. Như vậy guard vẫn cho mỗi agent đúng một file để ghi, và không agent nào sửa được phần Yêu cầu.

- Thư mục làm việc của một run: `.agent-run/<task>/` trong worktree (gitignore). `AGENT_TASK_DIR` trỏ tới đó; thêm `AGENT_TASK_FILE` trỏ tới file Ticket (chỉ đọc với agent).
- Runner, sau mỗi bước:
  - plan: thay mục `## Kế hoạch` của file Ticket bằng `plan.md`;
  - implement: thay mục `## Kết quả` bằng `report.md`;
  - finish: chép `metric.md` thành mục con `### Số đo` trong `## Kết quả`;
  - retro: đặt đề xuất retro dưới `## Kết quả` như hiện nay đặt trong `report.md`.

  Các phần khác của file giữ nguyên từng byte.

- Run tiếp tục (D43) coi bước plan đã xong khi file Ticket có mục `## Kế hoạch` không rỗng.
- `handoff.md` chỉ nằm trong thư mục làm việc; nó là ghi chú cho lần chạy sau, không phải lịch sử Ticket.
- Đọc và ghi frontmatter (`status`, `pr`, `approved`…) trên file Ticket.
- Tìm Ticket: `tasks/<trạng thái>/NN-slug.md`. Trong thời kỳ chuyển, vẫn đọc được `NN-slug/spec.md`; bỏ nhánh này ở Ticket chuyển của Storefront.
- Prompt, agent, skill, command và `check-docs.ts` nói theo file Ticket.

## Acceptance criteria

- [ ] Một run giả (`world.ts`) trên Ticket một file đi hết plan → implement → review → finish: file Ticket có `## Kế hoạch` và `## Kết quả`, phần `## Yêu cầu` và frontmatter (trừ trường runner đặt) giống hệt trước khi chạy.
- [ ] Run dừng ở plan rồi chạy lại không gọi planner lần hai.
- [ ] Guard: planner chỉ ghi được `.agent-run/<task>/plan.md`; implementer thêm `report.md`; không agent nào ghi được file Ticket.
- [ ] Ticket kiểu thư mục cũ vẫn chạy được tới khi Storefront chuyển xong.
- [ ] `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm docs:check` qua.

## Out of scope

- Chuyển các Ticket hiện có (Work Item `P0-DOC-CONS-SF`, chạy `scripts/migrate-tickets.mjs` của workspace).
- Đổi luồng trạng thái hay các situation của runner.
