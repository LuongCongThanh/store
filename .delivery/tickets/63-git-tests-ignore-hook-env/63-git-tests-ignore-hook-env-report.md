# 63-git-tests-ignore-hook-env: Report — results, evidence, review

|         |                                                                                                                                                                             |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [63-git-tests-ignore-hook-env](../../../docs/supporting/plan/tasks/done/63-git-tests-ignore-hook-env/spec.md) — Test tạo repo git tạm không bị biến GIT_* của hook làm lệch |
| Code    | `fix/63-git-tests-ignore-hook-env` — commits: `git log --oneline --grep "63-git-tests-ignore-hook-env"`                                                                     |
| Date    | 2026-12-23                                                                                                                                                                  |
| Mode    | full (slice S1)                                                                                                                                                             |
| Results | unit 13/13 (3 file của ticket) · `pnpm test` 702/702 · `pnpm test:tooling` xanh · real API —                                                                                |

## 1. Summary

Mọi lệnh `git` của test trên repo tạm chạy với `gitTestEnv()`, env đã bỏ mọi biến `GIT_*`. Lệnh tái hiện của ticket chạy trên repo thật cho 11/11 test xanh và không đổi config, branch, worktree hay HEAD. Push từ một worktree tạm qua pre-commit và pre-push thật thành công không cần `--no-verify`. Cả 4 AC đạt.

## 2. Results per AC

| AC   | Short text                                               | Tests                                                                                      | Data | Result | Evidence                                                                |
| ---- | -------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ---- | ------ | ----------------------------------------------------------------------- |
| AC01 | Lệnh tái hiện xanh, repo thật không đổi                  | `testkit.test.ts`, `checkout.test.ts`, `agent-guard.test.ts`; lệnh tái hiện trên repo thật | —    | ✅     | `evidence/63-git-tests-ignore-hook-env/logs/ac01-repro.md`, `e2e/AC01/` |
| AC02 | Push từ worktree qua pre-push không cần `--no-verify`    | Push từ worktree tạm sang repo bare cục bộ qua pre-commit, pre-push; `testkit.test.ts`     | —    | ✅     | `logs/ac02-worktree-push.md`                                            |
| AC03 | Không test nào gọi `git` trên repo tạm với `GIT_DIR` cha | `testkit.test.ts`; rà `grep -rn "'git'" scripts .claude --include=*.test.ts`               | —    | ✅     | `e2e/AC03/`                                                             |
| AC04 | `pnpm lint`, `pnpm typecheck`, `pnpm test` xanh          | gate verify                                                                                | —    | ✅     | `logs/`                                                                 |

Evidence index: `evidence/63-git-tests-ignore-hook-env/INDEX.md`. Look first: `logs/ac01-repro.md`, `logs/ac02-worktree-push.md`.

### Verification

Gate: `.delivery/63-git-tests-ignore-hook-env/logs/gate/verify/summary.md` (lint, typecheck, tests, boundaries, docs, scope, ac-trace, tooling-lint, tooling-tests xanh), `verification.json`. Thêm ngoài gate: `pnpm test` 103 file / 702 test xanh; `pnpm format:check` chỉ báo `.claude/settings.local.json` (file cục bộ bị git ignore toàn cục, không thuộc ticket).

Assertion: `scripts/agent-run/testkit.test.ts:46` (không helper: `user.name` lọt vào repo mồi), `:53-55` (có helper: repo mồi không đổi, commit nằm ở repo tạm), `:69` (chỉ biến `GIT_*` bị bỏ).

Trước khi sửa, lệnh tái hiện với `GIT_DIR` trỏ repo mồi: 2 failed; repo mồi nhận config, commit, branch `feat/x`, worktree. Không chạy lệnh đỏ trên repo thật.

## 3. External requests

—

## 4. Code review

Mode `main`: hai lượt Standards rồi Spec trong phiên chính, chung ngữ cảnh với lúc viết code. Chi tiết: `.delivery/63-git-tests-ignore-hook-env/logs/review-standards.md`, `review-spec.md`. Một vòng sửa, round check `review-r1` xanh.

### 4.1 Standards

| #   | Severity | File:line                              | Finding                                                  | Standard                          | Verdict                                |
| --- | -------- | -------------------------------------- | -------------------------------------------------------- | --------------------------------- | -------------------------------------- |
| 1   | fix      | `scripts/agent-run/testkit.test.ts:34` | `userConfig` nuốt mọi lỗi git, assertion có thể xanh giả | testing.md: helper không nuốt lỗi | fixed (`spawnSync`, chỉ nhận exit 0/1) |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line | Finding          | AC line | Verdict |
| --- | ---------------------------------------------- | --------- | ---------------- | ------- | ------- |
| —   | —                                              | —         | Không có finding | —       | —       |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                                | Enough? | Notes                                           |
| ---- | ------------------------------------------------------------ | ------- | ----------------------------------------------- |
| AC01 | `testkit.test.ts:52`, `:59-61`; lệnh tái hiện trên repo thật | yes     | đối chứng không helper chứng minh test có nghĩa |
| AC02 | push từ worktree tạm (`ac02-worktree-push.md`)               | yes     | chạy tay, không có test tự động                 |
| AC03 | `testkit.test.ts:75`; grep test gọi `git`                    | yes     | —                                               |
| AC04 | gate verify, `pnpm test`                                     | yes     | —                                               |

### 4.4 Scope

`check-scope` xanh (planned 5, shared 0). Không có file ngoài plan.

### 4.5 Requested changes

| Date | Request | Files | Tests |
| ---- | ------- | ----- | ----- |

## 5. Risks and open items

| #   | Item                                                                                                        | Severity | Owner      |
| --- | ----------------------------------------------------------------------------------------------------------- | -------- | ---------- |
| 1   | `run-hook.test.ts` chạy hook trên repo thật với `process.env`; không tạo repo tạm nên ngoài AC03, không đổi | low      | maintainer |
| 2   | Remote `scratch` ticket nhắc tới không còn trong config local; không cần dọn                                | info     | —          |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run scripts/agent-run/testkit.test.ts scripts/agent-run/checkout.test.ts .claude/hooks/agent-guard.test.ts
GIT_DIR=$(git rev-parse --git-dir) pnpm exec vitest run .claude/hooks/agent-guard.test.ts scripts/agent-run/checkout.test.ts
pnpm lint && pnpm typecheck && pnpm test && pnpm test:tooling
```
