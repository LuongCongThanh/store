---
status: ready-for-agent
blocked-by: []
pr:
kind: refactor
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: true
---

# Spec 63: Test tạo repo git tạm không bị biến `GIT_*` của hook làm lệch

Branch: `fix/63-git-tests-ignore-hook-env`

Work Item: `P0-FND-SF-GITENV` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`).

## Problem Statement

Push từ một git worktree làm pre-push (chạy `pnpm test`) thất bại ở hai file, dù chạy riêng thì đạt (2026-12-02, khi push branch `docs/59-62-shop-structure-tickets`):

- `scripts/agent-run/checkout.test.ts` > "switches two task branches in one Git checkout, preserving local edits and ignored files": `error: remote origin already exists.`
- `.claude/hooks/agent-guard.test.ts`: lỗi lúc nạp file, `git worktree add -q /tmp/guard-main-…-wt -b feat/x` thất bại.

Hậu quả không chỉ là test đỏ: lệnh `git` của test chạy vào repo thật. Lần 2026-12-02 nó đã đặt `core.bare=true` trong config chung (checkout chính bị coi là bare), ghi `user.name`/`user.email`/`commit.gpgsign` của test vào config local, thêm 4 commit rỗng "init" lên branch đang push, và tạo branch `feat/x` cùng worktree `/tmp/guard-main-*-wt`. Phải sửa tay. Remote `scratch` trỏ vào scratchpad của một phiên trước cũng có thể từ cùng lỗi này.

Git đặt `GIT_DIR` (và các biến `GIT_*` khác) cho hook khi chạy trong một worktree. Hai test tạo repo tạm nhưng truyền nguyên env của tiến trình cho lệnh `git`, nên lệnh chạy vào repo thật thay vì repo tạm. Tái hiện: `GIT_DIR=$(git rev-parse --git-dir) pnpm exec vitest run .claude/hooks/agent-guard.test.ts scripts/agent-run/checkout.test.ts`.

## Solution

Mọi chỗ test gọi `git` trên repo tạm dùng env đã bỏ các biến `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY` (hoặc mọi biến bắt đầu bằng `GIT_` trừ các biến cấu hình tác giả nếu test cần). Gom thành một helper test dùng chung nếu có từ hai chỗ trở lên. Kiểm thêm các test khác gọi `git` trong repo (`grep -rn "'git'" scripts .claude --include=*.test.ts`).

## Acceptance criteria

- [ ] Lệnh tái hiện ở trên xanh và không đổi config, ref hay worktree của repo thật (kiểm `git config --local --list`, `git branch`, `git worktree list` trước/sau).
- [ ] Push từ một git worktree qua pre-push không cần `--no-verify`.
- [ ] Không có test nào gọi `git` trên repo tạm với env chứa `GIT_DIR` của tiến trình cha.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test` xanh.
