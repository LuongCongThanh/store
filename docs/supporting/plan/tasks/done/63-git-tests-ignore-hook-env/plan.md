# Plan 63 — Test git tạm không kế thừa `GIT_*` của hook

Branch `fix/63-git-tests-ignore-hook-env` từ dev. Một PR, chỉ đổi test và helper test, không breaking change.

## Phạm vi

- Thêm `gitTestEnv()` vào `scripts/agent-run/testkit.ts`: trả bản sao `process.env` đã bỏ mọi biến `GIT_*`.
- `scripts/agent-run/checkout.test.ts`: helper `git` và `run` giả truyền `env: gitTestEnv()` cho `realRunner`, kể cả lệnh do `prepareCheckout` gọi.
- `.claude/hooks/agent-guard.test.ts`: helper `git` truyền `env: gitTestEnv()` cho `execFileSync`.
- Thêm `scripts/agent-run/testkit.test.ts`: test hồi quy bằng git thật.
- Không đổi `realRunner` hay hook runtime: chúng làm việc trên repo thật theo thiết kế. `run-hook.test.ts` chạy trên repo thật, không có repo tạm, nên ngoài phạm vi.

## Seams kiểm thử

- `testkit.test.ts`: đặt `GIT_DIR` trỏ một repo mồi, chạy `git init` và commit trong thư mục tạm với `gitTestEnv()`; commit nằm ở thư mục tạm, repo mồi không đổi. Cùng lệnh không có helper ghi vào repo mồi (chứng minh test có nghĩa). Kiểm cả việc bỏ `GIT_WORK_TREE`, `GIT_INDEX_FILE` và giữ biến khác.
- Lệnh tái hiện của ticket với `GIT_DIR` trỏ repo mồi: hai file test xanh, repo mồi và repo thật không đổi (so `git config --local --list`, `git branch`, `git worktree list`).
- Push branch ticket từ một worktree tạm khi publish, không `--no-verify`.

## Các bước

1. [ ] Viết `testkit.test.ts` (đỏ vì chưa có `gitTestEnv`), thêm `gitTestEnv` vào `testkit.ts`.
2. [ ] Dùng helper ở `checkout.test.ts` và `agent-guard.test.ts`; chạy lại lệnh tái hiện với repo mồi.
3. [ ] Rà lại mọi test gọi `git` (`grep -rn "'git'" scripts .claude --include=*.test.ts`).
4. [ ] Chạy gate: `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm lint:tooling`, `pnpm test:tooling`, `pnpm format:check`, `pnpm docs:check`.
5. [ ] Push từ một worktree tạm của branch ticket.

## Rủi ro

- Lệnh tái hiện gốc chạy vào repo thật và làm hỏng config; chỉ chạy với repo mồi.
- Trên Windows Git đặt `GIT_EXEC_PATH` cho hook; bỏ nó không ảnh hưởng vì `git` tự tìm đường dẫn của mình.
