# Report 63

- **PR:** #261
- **Ngày merge:** 2026-12-23

## Đã làm

- Thêm `gitTestEnv()` vào `scripts/agent-run/testkit.ts`: bản sao env đã bỏ mọi biến `GIT_*`.
- `scripts/agent-run/checkout.test.ts` và `.claude/hooks/agent-guard.test.ts` gọi `git` trên repo tạm với `gitTestEnv()`, kể cả lệnh do `prepareCheckout` chạy qua runner của test.
- Thêm `scripts/agent-run/testkit.test.ts`: test hồi quy bằng git thật dưới `GIT_DIR` trỏ một repo mồi, có ca đối chứng không dùng helper.

Nguyên nhân gốc: `agent-guard.test.ts:19` và `checkout.test.ts:16` không truyền `env`, nên kế thừa `GIT_DIR` mà Git đặt cho hook trong worktree. Trước khi sửa, lệnh tái hiện với `GIT_DIR` trỏ repo mồi cho 2 test đỏ, và repo mồi nhận config `user.*`, `remote.origin`, commit `init`/`base`, branch `feat/x`, worktree `guard-main-*-wt`, đúng như lần 2026-12-02.

## Lệch so với spec và rủi ro còn lại

- Không đổi `realRunner` hay hook runtime: chúng làm việc trên repo thật theo thiết kế; ticket chỉ nói lệnh của test.
- `scripts/run-hook.test.ts` chạy hook trên repo thật với `process.env`. Nó không tạo repo tạm nên nằm ngoài AC3; để nguyên.
- `.husky/pre-push` hiện chỉ chạy typecheck (không còn `pnpm test`). Worktree chưa chạy `pnpm install` thì chưa có `.husky/_` nên bỏ qua hook.
- Remote `scratch` ticket nhắc tới không còn trong config local.

## Test cũ đã chạm

`checkout.test.ts`, `agent-guard.test.ts`: chỉ thêm `env` cho lệnh `git`, không đổi assertion (`allow-test-changes: true`).

## Kiểm tra

- `pnpm exec vitest run scripts/agent-run/testkit.test.ts scripts/agent-run/checkout.test.ts .claude/hooks/agent-guard.test.ts`: 13/13 xanh.
- `pnpm lint`, `pnpm typecheck`, `pnpm docs:check`, `pnpm lint:tooling`, `pnpm test:tooling`: xanh (gate `.delivery/63-git-tests-ignore-hook-env/logs/gate/verify/summary.md`).
- `pnpm test`: 103 file, 702 test xanh.
- `pnpm format:check`: chỉ báo `.claude/settings.local.json`, file cục bộ của máy bị git ignore toàn cục, không thuộc ticket.

## Acceptance criteria: chạy tay

- AC1: `GIT_DIR=$(git rev-parse --git-dir) pnpm exec vitest run .claude/hooks/agent-guard.test.ts scripts/agent-run/checkout.test.ts` trên repo thật: 11/11 xanh; `git config --local --list`, `git branch`, `git worktree list`, HEAD giống hệt trước/sau.
- AC2: worktree tạm từ HEAD có 4 file của ticket, `corepack pnpm install --frozen-lockfile`, commit rồi `git push` sang repo bare cục bộ: pre-commit và pre-push (`tsc --noEmit`) chạy, push exit 0, không `--no-verify`. Worktree và branch probe đã xoá.
- AC3: `grep -rn "'git'" scripts .claude --include=*.test.ts`: chỉ hai test trên tạo repo tạm, cả hai dùng helper.

Bằng chứng: `evidence/63-git-tests-ignore-hook-env/INDEX.md`.

## Đề xuất cho môi trường
