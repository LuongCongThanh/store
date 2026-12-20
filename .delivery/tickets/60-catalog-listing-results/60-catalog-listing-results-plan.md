# 60-catalog-listing-results

Kế hoạch gốc `docs/supporting/plan/tasks/todo/60-catalog-listing-results/plan.md`.

## 0. Slices

| Slice | AC                           | Main files                                                                           | Unit / component tests                                                                    | E2E                            | Depends on |
| ----- | ---------------------------- | ------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------- | ------------------------------ | ---------- |
| S1    | AC05                         | `src/app/[locale]/(shop)/products/_lib/utils/catalogUrlState.ts`                     | `src/app/[locale]/(shop)/products/_lib/utils/catalogUrlState.filters.test.ts`             | —                              | —          |
| S2    | AC01, AC02, AC03, AC04, AC06 | `src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.tsx` | `src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx` | Chạy lại `e2e/catalog.spec.ts` | S1         |

## 1. Changes per AC

Số đo AC06 trong `docs/supporting/plan/tasks/todo/60-catalog-listing-results/metric.md`.

| AC   | Files (new / changed)                                                                                                                                                                                                                                                                                                                                                                                               | Change                                       | Strings / locale keys | Loading / error / empty          |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- | --------------------- | -------------------------------- |
| AC01 | `src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.tsx`, `src/app/[locale]/(shop)/categories/_lib/components/CategoryPageClient.tsx`, `src/app/[locale]/(shop)/products/_lib/components/listing/ProductsClient.tsx`                                                                                                                                                                    | Gắn module với slug và header                | product, common       | QueryState và CatalogProductGrid |
| AC02 | `src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.tsx`                                                                                                                                                                                                                                                                                                                                | Dùng next-intl                               | product, common       | QueryState và CatalogProductGrid |
| AC03 | `src/app/[locale]/(shop)/categories/_lib/components/CategoryClient.tsx`, `src/app/[locale]/(shop)/products/_lib/hooks/useCatalogListing.ts`, `src/app/[locale]/(shop)/products/_lib/utils/catalogUrlState.ts`                                                                                                                                                                                                       | Xoá CategoryClient và bỏ logic lọc trùng     | —                     | —                                |
| AC04 | `src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx`                                                                                                                                                                                                                                                                                                                           | Test hook thật với MSW                       | —                     | —                                |
| AC05 | `src/app/[locale]/(shop)/products/_lib/utils/catalogUrlState.filters.test.ts`                                                                                                                                                                                                                                                                                                                                       | Tách hàm và kiểm tra URL                     | —                     | —                                |
| AC06 | `delivery.config.json`, `.prettierignore`, `AGENTS.md`, `CLAUDE.md`, `.github/copilot-instructions.md`, `docs/supporting/delivery/onboarding.md`, `docs/supporting/plan/README.md`, `docs/supporting/plan/tasks/todo/60-catalog-listing-results/spec.md`, `docs/supporting/plan/tasks/todo/60-catalog-listing-results/plan.md`, `docs/supporting/plan/tasks/todo/60-catalog-listing-results/report.md`, `metric.md` | Ghi bằng chứng kiểm tra và cấu hình đã duyệt | —                     | —                                |

## 2. Tests per AC

| AC   | Unit / component (file and case)                                                                                                                                                     | E2E                                                                | Visual | Real API |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------ | ------ | -------- |
| AC01 | src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx Skeleton ban đầu, nút thử lại sau lỗi, lưới cũ mờ khi chuyển trang                           | `e2e/catalog.spec.ts` Đi từ cây danh mục tới danh sách             | —      | —        |
| AC02 | src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx Loading, lỗi, rỗng và xoá lọc dùng bản dịch tiếng Anh                                        | Kiểm tra thủ công trang tiếng Anh với truy vấn rỗng                | —      | —        |
| AC03 | src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx Cả hai route dùng cùng quy tắc xoá lọc, kiểm tra xoá CategoryClient bằng diff                | `e2e/catalog.spec.ts` Tải danh sách qua trang sản phẩm và danh mục | —      | —        |
| AC04 | src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx Retry tải lại, rỗng theo URL, xoá query, chuyển trang và header đúng tổng                    | `e2e/catalog.spec.ts` Chuyển trang và quay lại đúng URL            | —      | —        |
| AC05 | src/app/[locale]/(shop)/products/_lib/utils/catalogUrlState.filters.test.ts Không query hoặc chỉ category trả false, page, sort và giá trả true                                      | `e2e/catalog.spec.ts` Giữ sort và page sau reload                  | —      | —        |
| AC06 | src/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults.test.tsx Chạy cả bộ test, lint và boundaries, typecheck, format:check, docs:check, build, E2E catalog | `e2e/catalog.spec.ts` Chạy hồi quy catalog Chromium                | —      | —        |

## 3. Test data

MSW tại biên HTTP. Dùng fixture Playwright sẵn có cho hồi quy phân trang và điều hướng.

## 4. Shared-environment writes

Không ghi dữ liệu bên ngoài.

## 5. External requests

Không có.

## 6. Test → evidence map

Xem evidence-map.json. Kiểm tra thủ công vi/en, bàn phím, mobile và desktop.

Giữ nguyên định dạng tệp trạng thái và biên bản kiểm tra do dt sinh trong `.prettierignore` để bảo toàn mã kiểm tra nội dung.
