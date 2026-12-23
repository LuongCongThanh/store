# AC01: lệnh tái hiện trên repo thật

`GIT_DIR=$(git rev-parse --git-dir) pnpm exec vitest run .claude/hooks/agent-guard.test.ts scripts/agent-run/checkout.test.ts` (2026-12-23)

- vitest: 2 file, 11 test passed
- `git config --local --list`, `git branch`, `git worktree list --porcelain`, `git rev-parse HEAD` trước/sau: giống hệt
- Trước khi sửa (repo mồi qua `GIT_DIR`): 2 failed; repo mồi nhận `user.name=Checkout test`, `remote.origin`, commit `init`/`base`, branch `feat/x`, worktree `guard-main-*-wt`
