# 63-git-tests-ignore-hook-env: Test tạo repo git tạm không bị biến GIT_* của hook làm lệch — Spec

|                 |                                                                                                                              |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| Ticket          | [63-git-tests-ignore-hook-env](../../../docs/supporting/plan/tasks/todo/63-git-tests-ignore-hook-env/spec.md) · fcffde725a4b |
| Linked docs     | —                                                                                                                            |
| API contract    | —                                                                                                                            |
| External status | —                                                                                                                            |

## 1. What the ticket does

Hai test tooling tạo repo git tạm nhưng truyền nguyên env của tiến trình cho `git`. Khi chạy trong hook của một worktree, `GIT_DIR` trỏ vào repo thật nên lệnh của test ghi vào repo thật. Ticket cho các lệnh `git` của test chạy với env đã bỏ biến `GIT_*`, gom vào một helper dùng chung. Chỉ đổi code test và helper test; không đổi runtime của `agent-run` hay hook.

| Bug                |                                                                                                                  |
| ------------------ | ---------------------------------------------------------------------------------------------------------------- |
| Environment / role | Máy dev, test chạy với `GIT_DIR` của hook trong worktree                                                         |
| Steps to reproduce | Lệnh tái hiện của ticket (`GIT_DIR=… vitest run` hai file)                                                       |
| Actual → expected  | 2 test đỏ, repo của `GIT_DIR` bị ghi → test xanh, repo đó không đổi                                              |
| Red command        | `GIT_DIR=<repo mồi>/.git` + lệnh trên → 2 failed; repo mồi nhận config, commit `init`/`base`, `feat/x`, worktree |
| Root cause         | `agent-guard.test.ts:19` và `checkout.test.ts:16` không truyền `env`, kế thừa `GIT_DIR`; xác nhận bằng repo mồi  |
| Regression seam    | `gitTestEnv` trong `scripts/agent-run/testkit.ts`, git thật dưới `GIT_DIR` repo mồi                              |

Trace to origin:

| Bug line | Origin AC / decision (ticket, version)                        | Code today                                                             | Verdict |
| -------- | ------------------------------------------------------------- | ---------------------------------------------------------------------- | ------- |
| AC01     | Ticket 63 (fcffde725a4b), repo tạm phải độc lập với repo thật | test git dùng `process.env`, `agent-guard.test.ts:19`                  | bug     |
| AC02     | Ticket 63, push từ worktree không cần `--no-verify`           | `.husky/pre-push` chỉ còn typecheck; pre-commit chạy `git-policy:test` | bug     |
| AC03     | Ticket 63, không test nào kế thừa `GIT_DIR`                   | `checkout.test.ts:16-22`                                               | bug     |
| AC04     | Ticket 63, gate lint/typecheck/test                           | —                                                                      | bug     |

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                                                | Owner | Other service does | This project does                   | Screen / area | Mockup |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------ | ----------------------------------- | ------------- | ------ |
| AC01 | Lệnh tái hiện xanh và không đổi config, ref hay worktree của repo thật (kiểm `git config --local --list`, `git branch`, `git worktree list` trước/sau). | local | —                  | Test git chạy với env đã bỏ `GIT_*` | Tooling test  | —      |
| AC02 | Push từ một git worktree qua pre-push không cần `--no-verify`.                                                                                          | local | —                  | Push branch ticket từ một worktree  | Git hooks     | —      |
| AC03 | Không có test nào gọi `git` trên repo tạm với env chứa `GIT_DIR` của tiến trình cha.                                                                    | local | —                  | Helper chung, rà mọi test gọi `git` | Tooling test  | —      |
| AC04 | `pnpm lint`, `pnpm typecheck`, `pnpm test` xanh.                                                                                                        | local | —                  | Chạy gate                           | Toàn repo     | —      |

To code: AC01, AC02, AC03, AC04. External: —.

## 3. API

Không có API thay đổi.

## 4. Screens / modules

`testkit.ts`, `checkout.test.ts`, `agent-guard.test.ts`. Đã rà: `block-dangerous-git.test.ts` chỉ phân tích chuỗi, `git-policy.test.mjs` không gọi git, `run-hook.test.ts` chạy trên repo thật.

## 5. Questions and decisions

| #   | AC   | What is unclear               | Options                                | Recommendation (bound to the AC) | Decision                       | Source                                           | Long-lived? |
| --- | ---- | ----------------------------- | -------------------------------------- | -------------------------------- | ------------------------------ | ------------------------------------------------ | ----------- |
| Q1  | AC03 | Bỏ biến nào                   | 5 biến được liệt kê / mọi biến `GIT_*` | Mọi `GIT_*`; test tự đặt tác giả | Mọi `GIT_*`                    | Ticket 63, Solution ("hoặc mọi biến bắt đầu…")   | no          |
| Q2  | AC03 | Đặt helper ở đâu              | `testkit.ts` / file mới                | `testkit.ts`, đã là helper test  | `scripts/agent-run/testkit.ts` | default: copy patterns; hook đã import agent-run | no          |
| Q3  | AC01 | Có sửa `realRunner` runtime?  | Sửa runtime / chỉ sửa test             | Chỉ test; runtime chạy repo thật | Chỉ test                       | Ticket 63, Solution chỉ nói lệnh của test        | no          |
| Q4  | AC02 | Kiểm push từ worktree thế nào | Lệnh push thật / chỉ chạy hook         | Push branch ticket từ worktree   | Push thật lúc publish          | Ticket 63 AC02                                   | no          |
| Q5  | —    | Delivery target               | review / commit / push / pr            | pr                               | pr                             | AGENTS.md: task ready-for-agent được mở PR       | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
