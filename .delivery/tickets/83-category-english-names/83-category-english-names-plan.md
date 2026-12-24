# 83-category-english-names: Plan

Spec: [83-category-english-names-spec.md](83-category-english-names-spec.md) (decisions and questions: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/todo/83-category-english-names/plan.md`.

## 0. Slices

| Slice | AC         | Main files                                                             | Unit / component tests                                                       | E2E                   | Depends on |
| ----- | ---------- | ---------------------------------------------------------------------- | ---------------------------------------------------------------------------- | --------------------- | ---------- |
| S1    | AC01, AC03 | `CategoryNode`, `toCategory`, `catalogQuery`, `useCategoryTree`        | `catalog.mapper.test.ts`, `catalogQuery.test.ts`, `useCategoryTree.test.tsx` | —                     | —          |
| S2    | AC02, AC03 | `CategoryPageClient.tsx`, `src/lang/{vi,en}/product.json`; E2E fixture | `CategoryPageClient.test.tsx`                                                | `e2e/catalog.spec.ts` | S1         |

## 1. Changes per AC

| AC   | Files (new / changed)    | Change                                                                                                    | Strings / locale keys               | Loading / error / empty        |
| ---- | ------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------------------------- | ------------------------------ |
| AC01 | Danh sách AC01 dưới bảng | `CategoryNode.nameEn?`; mapper `name ← nameVi`; `localizeCategoryData`; `select` theo locale              | —                                   | Không đổi                      |
| AC02 | Danh sách AC02 dưới bảng | Breadcrumb và trạng thái không tìm thấy qua `useTranslations('product')` (`categoryPage.*`, `categories`) | `product.categoryPage.*` hai locale | Trạng thái không tìm thấy dịch |
| AC03 | Danh sách AC03 dưới bảng | Fixture E2E thêm danh mục có và thiếu bản dịch; spec đọc HTML server và UI                                | —                                   | —                              |

Files:

- AC01: src/app/[locale]/(shop)/products/_lib/api/catalog.api.ts, src/app/[locale]/(shop)/products/_lib/api/catalog.mapper.ts, src/app/[locale]/(shop)/products/_lib/api/catalog.mapper.test.ts, src/app/[locale]/(shop)/products/_lib/queries/catalogQuery.ts, src/app/[locale]/(shop)/products/_lib/queries/catalogQuery.test.ts, src/app/[locale]/(shop)/products/_lib/queries/useCategoryTree.ts
- AC02: src/app/[locale]/(shop)/categories/_lib/components/CategoryPageClient.tsx, src/app/[locale]/(shop)/categories/_lib/components/CategoryPageClient.test.tsx, src/lang/vi/product.json, src/lang/en/product.json
- AC03: src/app/[locale]/(shop)/products/_lib/queries/useCategoryTree.test.tsx, e2e/support/catalog-fixtures.ts, e2e/catalog.spec.ts, docs/supporting/plan/tasks/todo/83-category-english-names/spec.md, docs/supporting/plan/tasks/todo/83-category-english-names/plan.md, docs/supporting/plan/tasks/todo/83-category-english-names/report.md, docs/supporting/plan/README.md

Shared files (G1 approves each): none. `catalog.api.ts` và `useCategoryTree.ts` là `_lib` của route sở hữu catalog; người đọc khác (`DesktopMegaMenu`, `MobileNav`, `CategoryNav`, `SectionReadyToWear`) không đổi code, test của chúng chạy lại trong gate.

## 2. Tests per AC

Test design: `.delivery/83-category-english-names/test-design.json`.

| AC   | Unit / component (file: case)                                                                                                  | E2E (TC: case)                                                                                                               | Visual | Real API |
| ---- | ------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------- | ------ | -------- |
| AC01 | catalog.mapper.test.ts: TC-CAT-001 giữ `nameVi` và `nameEn`; catalogQuery.test.ts: TC-CAT-002 en, TC-CAT-003 vi                | TC-CAT-010: `/en/categories/khan-quang` hiện "Scarves", `that-lung` hiện "Thắt lưng"                                         | —      | —        |
| AC02 | CategoryPageClient.test.tsx: TC-CAT-005 en có bản dịch, TC-CAT-006 en thiếu bản dịch, TC-CAT-007 không tìm thấy, TC-CAT-008 vi | TC-CAT-010: breadcrumb, cây danh mục và URL có bộ lọc giữ nguyên ở en                                                        | —      | —        |
| AC03 | useCategoryTree.test.tsx: TC-CAT-004 đổi locale trên cache đã có dữ liệu, không gọi lại API                                    | TC-CAT-009: HTML server của `/vi` và `/en` không có tên của locale kia, hydrate không lỗi (Q7); TC-CAT-010: UI sau hydration | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/83-category-english-names/evidence-map.json`: TC-CAT-001..003 → AC01; TC-CAT-005..008 → AC02; TC-CAT-004, 009, 010 → AC03.

## 7. Review round 1

Sửa S1/P4 (gỡ format `genderOptions`), S2 (comment provider), P2 (fixture `name` khác `nameVi`), P3 (kiểm combobox Gender). Gate `review-r1` GREEN với `CI=1`.
