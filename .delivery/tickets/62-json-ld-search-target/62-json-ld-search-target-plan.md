# 62-json-ld-search-target: Plan

Spec: [62-json-ld-search-target-spec.md](62-json-ld-search-target-spec.md) (decisions and questions: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/done/62-json-ld-search-target/plan.md`.

## 0. Slices

| Slice | AC                     | Main files                                                       | Unit / component tests                                                     | E2E                  | Depends on |
| ----- | ---------------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- | -------------------- | ---------- |
| S1    | AC01, AC02, AC03, AC04 | `src/app/[locale]/(shop)/layout.tsx`, `src/shared/config/env.ts` | `src/app/[locale]/(shop)/layout.test.tsx`, `src/shared/config/env.test.ts` | `e2e/search.spec.ts` | —          |

## 1. Changes per AC

| AC   | Files (new / changed)                                                                                                                                                                                                                  | Change                                                                 | Strings / locale keys | Loading / error / empty |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | src/app/[locale]/(shop)/layout.tsx, src/shared/config/env.ts                                                                                                                                                                           | `target` → `${origin}/${locale}/search?q=…`; `readSiteOrigin()` từ env | —                     | —                       |
| AC02 | src/app/[locale]/(shop)/layout.test.tsx, src/shared/config/env.test.ts                                                                                                                                                                 | test đọc JSON-LD cho `vi`, `en`; test `readSiteOrigin`                 | —                     | —                       |
| AC03 | —                                                                                                                                                                                                                                      | chạy `e2e/search.spec.ts`                                              | —                     | —                       |
| AC04 | docs/supporting/plan/tasks/done/62-json-ld-search-target/plan.md, docs/supporting/plan/tasks/done/62-json-ld-search-target/report.md, docs/supporting/plan/tasks/done/62-json-ld-search-target/spec.md, docs/supporting/plan/README.md | gate repo                                                              | —                     | —                       |

Shared files (G1 approves each): `src/shared/config/env.ts` thêm một reader mới, không đổi `parseEnv` hay `readServerApiOrigin`.

## 2. Tests per AC

Test design: `.delivery/62-json-ld-search-target/test-design.json`.

| AC   | Unit / component (file: case)                                                                                   | E2E (TC: case)                                                                  | Visual | Real API |
| ---- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ------ | -------- |
| AC01 | layout.test.tsx: `vi` và `en` trỏ `/{locale}/search?q=` của origin cấu hình; env.test.ts: bỏ `/` cuối, mặc định | Chạy tay: SSR `/vi/search?q=ao`, `/en/search?q=ao` trên dev server, đọc JSON-LD | —      | —        |
| AC02 | layout.test.tsx: đúng một thẻ `application/ld+json`, kiểm `target`, `url`, `query-input`                        | Chạy tay: như AC01                                                              | —      | —        |
| AC03 | SearchClient.test.tsx: liệt kê sản phẩm khớp từ khoá, trạng thái rỗng khi không khớp                            | e2e/search.spec.ts: `/vi/search?q=` liệt kê sản phẩm khớp, trạng thái rỗng      | —      | —        |
| AC04 | step:lint, step:typecheck, step:tests                                                                           | Gate `pnpm format:check`                                                        | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/62-json-ld-search-target/evidence-map.json`: test của `layout.test.tsx` → AC01-AC02; test `readSiteOrigin` → AC01; bốn test của `e2e/search.spec.ts` và hai test của `SearchClient.test.tsx` → AC03; `step:*` → AC04.
