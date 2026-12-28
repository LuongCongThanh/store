# 85-search-e2e-cold-start-flake: Plan

Spec: [85-search-e2e-cold-start-flake-spec.md](85-search-e2e-cold-start-flake-spec.md). Mode: full.

## 0. Slices

| Slice | AC                           | Main files                                                                                      | Unit / component tests            | E2E                  | Depends on |
| ----- | ---------------------------- | ----------------------------------------------------------------------------------------------- | --------------------------------- | -------------------- | ---------- |
| S1    | AC01, AC02, AC03, AC04, AC05 | `e2e/support/warm-routes.ts`, `playwright.config.ts`, `docs/supporting/delivery/gotchas/e2e.md` | `e2e/support/warm-routes.test.ts` | `e2e/search.spec.ts` | —          |

## 1. Changes per AC

| AC   | Files (new / changed)                                                                                                                                                                                                                                                                                       | Change                                                      | Strings / locale keys | Loading / error / empty |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | `e2e/support/warm-routes.ts`, `playwright.config.ts`                                                                                                                                                                                                                                                        | `globalSetup` mở ba route của luồng tìm kiếm                | —                     | Route lỗi thì dừng lượt |
| AC02 | `e2e/support/warm-routes.ts`                                                                                                                                                                                                                                                                                | Mở lần lượt, mỗi lúc một route                              | —                     | —                       |
| AC03 | `playwright.config.ts`                                                                                                                                                                                                                                                                                      | Không đổi `timeout`, `expect.timeout`                       | —                     | —                       |
| AC04 | `docs/supporting/plan/tasks/todo/85-search-e2e-cold-start-flake/spec.md`, `docs/supporting/plan/tasks/todo/85-search-e2e-cold-start-flake/plan.md`, `docs/supporting/plan/tasks/todo/85-search-e2e-cold-start-flake/report.md`, `docs/supporting/plan/README.md`, `docs/supporting/delivery/gotchas/e2e.md` | Nguyên nhân, bằng chứng; sửa gotcha đang ghi sai cách xử lý | —                     | —                       |
| AC05 | —                                                                                                                                                                                                                                                                                                           | —                                                           | —                     | —                       |

## 2. Tests per AC

Test design: `.delivery/85-search-e2e-cold-start-flake/test-design.json`.

| AC   | Unit / component (file: case)                                                                 | E2E (TC: case)                                   | Visual | Real API |
| ---- | --------------------------------------------------------------------------------------------- | ------------------------------------------------ | ------ | -------- |
| AC01 | `e2e/support/warm-routes.test.ts`: TC-WARM-001 mở đủ ba route; TC-WARM-002 route lỗi thì dừng | `e2e/search.spec.ts`: 5 lượt sau build, 1 worker | —      | —        |
| AC02 | `e2e/support/warm-routes.test.ts`: TC-WARM-001 mỗi lúc một route                              | `e2e/search.spec.ts`: 5 lượt, số worker mặc định | —      | —        |
| AC03 | `e2e/support/warm-routes.test.ts`: chạy trong giới hạn thời gian mặc định                     | `e2e/search.spec.ts` không đổi                   | —      | —        |
| AC04 | `e2e/support/warm-routes.test.ts`: TC-WARM-001 chứng minh cách sửa mà report nêu              | `docs:check` trên report                         | —      | —        |
| AC05 | `e2e/support/warm-routes.test.ts` cùng toàn bộ test trong gate                                | gate: lint, typecheck, test, format              | —      | —        |

## 3. Test data (capability `real-api`)

Không dùng.

## 4. Shared-environment writes (approved at G1)

Không có.
