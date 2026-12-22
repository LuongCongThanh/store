# Report 80

- **PR:** #246
- **Ngày merge:** 2026-12-07

## Đã làm

- `scripts/agent-run/ticket-file.ts` (mới): nhận một mục trong `tasks/<trạng thái>/` là Ticket một file `NN-slug.md` hay thư mục cũ `NN-slug/spec.md`; đọc và thay một mục `## ` (bỏ qua heading trong code fence, phần còn lại giữ nguyên); thêm mục còn thiếu theo thứ tự Yêu cầu → Kế hoạch → Kết quả; dời heading của plan và report xuống đúng cấp.
- `tasks.ts`: `readTasks` đọc cả hai kiểu, `Task.oneFile`; `ticketPathIn` và `taskDirIn` chọn file Ticket và thư mục làm việc. Ticket một file làm việc ở `.agent-run/<task>/` (đã gitignore).
- `context.ts`: thêm `AGENT_TASK_FILE`; `taskPaths(ctx)` đưa đường dẫn cho prompt. `prompts.ts`: prompt của Ticket một file nói rõ file Ticket chỉ đọc và chỗ ghi plan.md/report.md; prompt của Ticket cũ giữ nguyên chữ.
- `plan-step.ts`: chép `plan.md` vào `## Kế hoạch` ngay sau planner. Resume bỏ qua planner khi thư mục làm việc còn `plan.md` (chép lại nếu run chết giữa chừng) hoặc mục `## Kế hoạch` đã có nội dung.
- `finish-step.ts`: trước commit, chép `report.md` (kèm đề xuất retro) và `metric.md` (thành `### Số đo`) vào `## Kết quả`; `syncSpec` ghi trạng thái vào file Ticket.
- `checkout.ts`, `run.ts`, `implement-step.ts`, `retro-step.ts`, `handoff-step.ts`: dùng file Ticket và thư mục làm việc mới. `verify-gates` nhận `--task-file` (vẫn nhận `--task-dir`); `readSpecInfo` và Stop hook đọc frontmatter từ file Ticket.
- Guard (`.claude/hooks/lib/guard.ts`, hook Claude và Codex): khi `AGENT_RUN` bật, chặn ghi file Ticket (`AGENT_TASK_FILE`) ở mọi phase, kể cả qua redirect hay `approved`.
- `scripts/check-docs.ts`: kiểm Ticket một file như thư mục (trạng thái theo thư mục, `kind`, blocker, link trong chỉ mục, trùng số).
- Agent planner/implementer/reviewer, skill `plan-task` và `storefront-workflow` (kèm bản mirror `.github/skills/`), command `implement-issue`, `docs/agents/runner.md` (biến môi trường, luật guard, luồng ghép), `docs/agents/issue-tracker.md`.

## Lệch so với spec và rủi ro còn lại

- Spec ghi "implement: thay `## Kết quả` bằng report.md" sau mỗi bước. Runner chép report một lần, ngay trước commit: report còn đổi ở vòng sửa và bước retro, và resume vẫn đọc `.agent-run/<task>/report.md`. Kết quả cuối giống nhau.
- Guard giờ chặn agent ghi cả `spec.md` của Ticket cũ trong agent-run. Trước đây chính sách mở cho phép; không prompt nào yêu cầu agent sửa spec.
- Resume coi `## Kế hoạch` có nội dung là đã có plan. Ticket mới phải để trống mục này (đã ghi ở `runner.md`); nếu người chép cả dòng hướng dẫn của khuôn vào thì planner bị bỏ qua.
- Câu hỏi của planner vẫn thêm mục `## Câu hỏi cho người duyệt` ở cuối file Ticket, sau `## Kết quả`.

## Test cũ đã chạm

- `run.test.ts`: test `verify-gates` đổi từ `--task-dir <thư mục>` sang `--task-file <spec.md>`.
- `implementer-stop.test.ts`: `checkTestPresence` nhận `ticket` thay cho `taskDir`.

## Kiểm tra

- `pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm docs:check`: pass.
- `pnpm test`: 101 file, 695 test pass. Lần chạy đầu có `src/shared/api/backend-client.test.ts` timeout 10 giây khi cả bộ chạy song song; chạy lại pass. `scripts/agent-run/codex.test.ts` ("blocks aliases and shell patterns…") fail khi chạy riêng file, cả trên code trước thay đổi này; khi chạy cả bộ thì pass.
- Test mới: `ticket-file.test.ts` (6), 5 test "one-file Ticket" trong `run.test.ts` (run đủ bước, env và prompt, resume sau khi dừng ở plan, bỏ planner khi đã có plan, câu hỏi vào file Ticket), 8 dòng guard cho Ticket một file, 1 test `check-docs`.

## Acceptance criteria: chạy tay

- Chưa chạy agent-run thật trên một Ticket một file; các tiêu chí được kiểm bằng run giả trong `world.ts`.
