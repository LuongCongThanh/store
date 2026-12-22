# Plan 60 — Dùng chung kết quả catalog

Branch `fix/60-catalog-listing-results` từ dev. Một PR giữ nguyên API.

## Phạm vi

Trong `src/app/[locale]/(shop)/`, sửa products/_lib/utils/catalogUrlState.ts, products/_lib/hooks/useCatalogListing.ts (chú thích), products/_lib/components/listing/ProductsClient.tsx, thêm CatalogListingResults.tsx cạnh đó, đổi categories/_lib/components/CategoryPageClient.tsx và bỏ CategoryClient.tsx.

## Seams kiểm thử

- AC5 dùng catalogUrlState.filters.test.ts cho query rỗng, category, page, sort và giá.
- AC1–4 dùng CatalogListingResults.test.tsx với hook thật, MSW, router giả, kiểm tra loading, retry, rỗng, xoá lọc, tổng, phân trang, dữ liệu cũ và tiếng Anh. Kiểm tra thêm bằng Chromium và tìm tham chiếu cũ.
- AC6 dùng các lệnh cấp repo.

## Các bước

1. [x] S1 thêm test rồi tách hasActiveFilters.
2. [x] S2 dùng QueryState, CatalogGridSkeleton, CatalogProductGrid, Pagination và useCatalogListing một lần cho mỗi trang. Giữ tiêu đề khi chưa có tổng. Theo fashion-storefront-ui-director kiểm tra vi/en, bàn phím, focus, mobile và desktop ở các trạng thái trên.
3. [x] Chạy pnpm lint, pnpm typecheck, pnpm test, pnpm format:check, pnpm docs:check, pnpm build và Playwright catalog.

## Rủi ro

Giữ slug route khi xoá query. Tránh báo tổng bằng 0 trước khi có dữ liệu. Không thay đổi hợp đồng backend.
