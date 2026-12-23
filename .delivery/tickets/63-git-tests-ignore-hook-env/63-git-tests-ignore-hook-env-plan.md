# 63-git-tests-ignore-hook-env: Plan

Spec: [63-git-tests-ignore-hook-env-spec.md](63-git-tests-ignore-hook-env-spec.md) (decisions and questions: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/done/63-git-tests-ignore-hook-env/plan.md`.

## 0. Slices

| Slice | AC                     | Main files                                                                                                | Unit / component tests                                                                                         | E2E | Depends on |
| ----- | ---------------------- | --------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | --- | ---------- |
| S1    | AC01, AC02, AC03, AC04 | `scripts/agent-run/testkit.ts`, `scripts/agent-run/checkout.test.ts`, `.claude/hooks/agent-guard.test.ts` | `scripts/agent-run/testkit.test.ts`, `scripts/agent-run/checkout.test.ts`, `.claude/hooks/agent-guard.test.ts` | —   | —          |

## 1. Changes per AC

| AC   | Files (new / changed)                                                                                                                                                                                                                              | Change                                               | Strings / locale keys | Loading / error / empty |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | scripts/agent-run/checkout.test.ts, .claude/hooks/agent-guard.test.ts                                                                                                                                                                              | lệnh `git` của test dùng `env: gitTestEnv()`         | —                     | —                       |
| AC02 | —                                                                                                                                                                                                                                                  | push từ worktree tạm lúc publish, kiểm hook không đỏ | —                     | —                       |
| AC03 | scripts/agent-run/testkit.ts, scripts/agent-run/testkit.test.ts                                                                                                                                                                                    | `gitTestEnv()` bỏ mọi biến `GIT_*`, giữ biến khác    | —                     | —                       |
| AC04 | docs/supporting/plan/tasks/done/63-git-tests-ignore-hook-env/plan.md, docs/supporting/plan/tasks/done/63-git-tests-ignore-hook-env/report.md, docs/supporting/plan/tasks/done/63-git-tests-ignore-hook-env/spec.md, docs/supporting/plan/README.md | gate repo                                            | —                     | —                       |

Shared files (G1 approves each): không có (`scripts/` và `.claude/` nằm ngoài `sharedPaths`; `testkit.ts` chỉ test dùng).

## 2. Tests per AC

Test design: `.delivery/63-git-tests-ignore-hook-env/test-design.json`.

| AC   | Unit / component (file: case)                                                                                                                                       | E2E (TC: case)                                                                         | Visual | Real API |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- | ------ | -------- |
| AC01 | scripts/agent-run/testkit.test.ts: commit trong repo tạm dưới `GIT_DIR` của repo mồi nằm ở repo tạm, repo mồi không đổi; checkout.test.ts, agent-guard.test.ts xanh | Lệnh tái hiện với `GIT_DIR` trỏ repo mồi: 2 file xanh, repo thật và repo mồi không đổi | —      | —        |
| AC02 | scripts/agent-run/testkit.test.ts: lệnh git của test không còn kế thừa `GIT_*` của hook                                                                             | Chạy tay: `git push` branch ticket từ worktree tạm, không `--no-verify`                | —      | —        |
| AC03 | scripts/agent-run/testkit.test.ts: `gitTestEnv` bỏ `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, giữ `PATH`; không helper thì lệnh lệch                             | Rà `grep -rn "'git'" scripts .claude --include=*.test.ts`                              | —      | —        |
| AC04 | step:lint, step:typecheck, step:tests                                                                                                                               | Gate `pnpm test:tooling` xanh                                                          | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/63-git-tests-ignore-hook-env/evidence-map.json`: hai test của `testkit.test.ts` → AC01, AC03; `step:lint`, `step:typecheck`, `step:tests` → AC04; AC02 chạy tay, ghi ở report.
