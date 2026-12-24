# AC02: push từ một git worktree qua hook

Probe 2026-12-23 (`ac02-probe63.sh` trong scratchpad của phiên): worktree tạm từ HEAD, chép 4 file của ticket, `corepack pnpm install --frozen-lockfile`, commit rồi `git push` sang repo bare cục bộ, không `--no-verify`.

- pre-commit chạy (`node --test scripts/git-policy.test.mjs`, lint-staged): commit exit 0
- pre-push chạy (`tsc --noEmit && tsc --noEmit -p tsconfig.scripts.json`): push exit 0
- Worktree và branch probe đã xoá; repo thật không đổi
- Lưu ý: `.husky/_` chỉ có sau `pnpm install` trong worktree; worktree chưa cài sẽ bỏ qua hook
