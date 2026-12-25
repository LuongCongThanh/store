# 86-api-contract-bump: Plan

Spec: [86-api-contract-bump-spec.md](86-api-contract-bump-spec.md) (decisions and questions: spec section 5). Mode: full. Repository plan: [plan.md](../../../docs/supporting/plan/tasks/todo/86-api-contract-bump/plan.md).

## 0. Slices

| Slice | AC                     | Main files                                                                                                              | Unit / component tests                             | E2E                                | Depends on |
| ----- | ---------------------- | ----------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------- | ---------------------------------- | ---------- |
| S1    | AC01, AC02, AC03, AC06 | `scripts/gen-api.mjs`, `generated/openapi.ts`, `catalog.api.ts`, `catalog.mapper.ts`, `e2e/support/catalog-fixtures.ts` | `catalog.mapper.test.ts`, `backend-client.test.ts` | `catalog`, `pdp`, `search`, `home` | —          |
| S2    | AC04                   | `hooks/useVariantSelection.ts`, `e2e/support/catalog-fixtures.ts`                                                       | `useVariantSelection.test.ts`                      | TC-IMG-006                         | S1         |

AC05 kiểm ở verify (build + be-demo local), không có slice code.

## 1. Changes per AC

| AC   | Files (new / changed)                                        | Change                                                     | Strings / locale keys | Loading / error / empty |
| ---- | ------------------------------------------------------------ | ---------------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | `scripts/gen-api.mjs`, `src/shared/api/generated/openapi.ts` | Pin `openapi-v0.24.0`; `pnpm gen:api`                      | —                     | —                       |
| AC02 | `src/shared/api/backend-client.test.ts`                      | Header `X-Client-Surface`; `/cart/me/items`; giữ assertion | —                     | —                       |
| AC03 | `products/_lib/api/catalog.api.ts`, `catalog.mapper.ts`      | `colorId: string \| null` (`null` = ảnh chung)             | —                     | —                       |
| AC04 | `products/_lib/hooks/useVariantSelection.ts`                 | Ảnh màu ∪ ảnh chung, rỗng → mọi ảnh, ảnh chính đầu         | —                     | Placeholder giữ         |
| AC06 | `e2e/support/catalog-fixtures.ts`, `e2e/pdp.spec.ts`         | Trường bắt buộc mới (Hàng có sẵn); ảnh `p-1`               | —                     | —                       |

Tracker và tài liệu: `docs/supporting/plan/tasks/todo/86-api-contract-bump/plan.md`, `report.md`, `spec.md`, `docs/supporting/plan/README.md`, `docs/supporting/delivery/gotchas/e2e.md`.

Shared files (G1 approves each):

| File                                    | Why the feature is not enough   | Default kept                         | Consumers                                            |
| --------------------------------------- | ------------------------------- | ------------------------------------ | ---------------------------------------------------- |
| `src/shared/api/generated/openapi.ts`   | File sinh từ contract (AC01)    | Path `ENDPOINTS.contract` giữ nguyên | `endpoints.ts`, `backend-client.ts`, mapper, fixture |
| `src/shared/api/backend-client.test.ts` | `tsc` lỗi với contract mới (Q2) | Assertion không đổi                  | —                                                    |

## 2. Tests per AC

Test design: `.delivery/86-api-contract-bump/test-design.json`.

| AC   | Unit / component (file: case)                                                           | E2E (TC: case)                                   | Visual | Real API |
| ---- | --------------------------------------------------------------------------------------- | ------------------------------------------------ | ------ | -------- |
| AC01 | `pnpm gen:api` không diff; CI `openapi-contract`                                        | spec catalog hiện có trên fixture DTO mới        | —      | —        |
| AC02 | `pnpm typecheck` (`satisfies`); `backend-client.test.ts`                                | spec catalog hiện có                             | —      | —        |
| AC03 | `catalog.mapper.test.ts`: TC-IMG-001 giữ `colorId: null`                                | TC-IMG-006                                       | —      | —        |
| AC04 | `useVariantSelection.test.ts`: TC-IMG-002, TC-IMG-003, TC-IMG-004, TC-IMG-005 (bảng Q3) | TC-IMG-006: chọn màu đen → ảnh đen rồi ảnh chung | —      | —        |
| AC05 | HTML server 4 trang với be-demo :8080 (Q6)                                              | —                                                | —      | —        |
| AC06 | gate verify + `pnpm format:check`                                                       | `catalog`, `pdp`, `search`, `home`               | —      | —        |

## 3. Test data (capability `real-api`)

Off. AC05 đọc be-demo local đang chạy ở :8080 (Q6); không ghi dữ liệu.

## 4. Shared-environment writes (approved at G1)

Không có.

## 5. External requests

Không có.

## 6. Test → evidence map

`.delivery/86-api-contract-bump/evidence-map.json`: TC-IMG-001 → AC03, TC-IMG-002..006 → AC04, typecheck → AC01-AC02, gate → AC06, smoke real-backend → AC05.

## 7. Review round 1

S1: test TC-IMG-001 thay `as unknown as` bằng builder `detailDto`/`imageDto`. P1: chạy `pnpm format:check`, format artifact ticket.
