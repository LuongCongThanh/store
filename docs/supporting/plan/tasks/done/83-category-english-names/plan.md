# Plan 83: Tên danh mục theo ngôn ngữ storefront

Branch: `fix/83-category-english-names` (từ `dev`). Một PR, không breaking change. Plan chi tiết: `.delivery/tickets/83-category-english-names/83-category-english-names-plan.md`.

## Phạm vi

- `products/_lib/api/catalog.api.ts`: `CategoryNode` thêm `nameEn?: string`; `name` là tên tiếng Việt (`nameVi`).
- `products/_lib/api/catalog.mapper.ts`: `toCategory` giữ cả hai tên, bỏ `nameEn` khi contract trả `null`.
- `products/_lib/queries/catalogQuery.ts`: `localizeCategoryData(data, locale)` chọn `nameEn ?? name` khi locale `en`.
- `products/_lib/queries/useCategoryTree.ts`: `select` theo `useLocale()`; cache giữ một bản cho cả hai locale, đổi locale không gọi lại API.
- `categories/_lib/components/CategoryPageClient.tsx`: breadcrumb và trạng thái không tìm thấy dịch qua `product.categoryPage.*`; breadcrumb có `aria-label`.
- `src/lang/{vi,en}/product.json`: thêm `categoryPage` (`breadcrumbLabel`, `home`, `notFoundTitle`, `notFoundDescription`).
- `e2e/support/catalog-fixtures.ts`: thêm `khan-quang` (có `nameEn` "Scarves") và `that-lung` (thiếu bản dịch) dưới `accessories`.
- Ngoài phạm vi: `MobileNav` "Tất cả {name}" (chuỗi ghép), ảnh danh mục.

## Seams kiểm thử

- Unit: `catalog.mapper.test.ts` (TC-CAT-001), `catalogQuery.test.ts` (TC-CAT-002, 003).
- Hook: `useCategoryTree.test.tsx` (TC-CAT-004) đổi locale trên cache sẵn, không có handler MSW.
- Component: `CategoryPageClient.test.tsx` (TC-CAT-005..008) với MSW và catalog thật hai locale.
- E2E: `e2e/catalog.spec.ts` TC-CAT-009 (HTML server ba URL, không lỗi hydration), TC-CAT-010 (UI en, fallback, URL có bộ lọc).

## Các bước

1. [x] S1: kiểu, mapper, `localizeCategoryData`, `select` trong `useCategoryTree`.
2. [x] S2: chuỗi trang danh mục hai locale, fixture và spec E2E.
3. [ ] Gate final, verify, review, report.

## Rủi ro

- Trang danh mục stream qua Suspense: HTML đầu chỉ có fallback, nên TC-CAT-009 kiểm HTML không chứa tên locale kia thay vì tìm `<h1>` (Q7).
- App chưa có nút đổi ngôn ngữ: đổi locale được kiểm ở mức hook (Q6).
