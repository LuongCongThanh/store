# Report 60

- **PR** [#251](https://github.com/LuongCongThanh/store/pull/251)
- **Ngày merge** Chưa merge.

## Đã làm

ProductsClient và CategoryPageClient dùng CatalogListingResults. Mỗi lưới gọi useCatalogListing một lần, dùng API catalog hiện có, giữ tiêu đề lúc tải và chỉ hiện tổng khi có dữ liệu. Xoá CategoryClient và tách hasActiveFilters.

## Lệch so với spec và rủi ro còn lại

Header nhận thêm undefined lúc chưa có tổng để tránh hiện số 0 sai. Chỉ dịch các trạng thái lưới. Breadcrumb và tên danh mục nằm ngoài phạm vi này. Có cảnh báo hydration liên quan thanh tiến trình khi chạy Playwright dev, không ngăn thao tác kiểm thử.

## Test cũ đã chạm

Không sửa test cũ. Thêm CatalogListingResults.test.tsx và catalogUrlState.filters.test.ts.

## Kiểm tra

- pnpm exec vitest run catalogUrlState.filters.test.ts CatalogListingResults.test.tsx qua 7/7. Hai ca hàm lọc và năm ca component với hook thật, MSW.
- pnpm test qua 702/702. pnpm lint kiểm tra 877 cạnh, pnpm typecheck, pnpm docs:check và pnpm build qua.
- Sau review PR: ca skeleton kiểm không có spinner `role="status"`, vì icon của spinner cũng `aria-hidden`. Bỏ skeleton thì ca này fail. `ProductsClient` đọc `?category=` một lần và truyền `categorySlug`. pnpm test qua 702/702, pnpm lint và pnpm typecheck qua, prettier --check qua trên mọi file của PR.
- pnpm exec playwright test e2e/catalog.spec.ts --project=chromium qua 3/3. Dùng cổng 3160 thay 3000 đang bận, fixture 4010. Build với NEXT_PUBLIC_SITE_URL=http://127.0.0.1:3101 API_ORIGIN=http://127.0.0.1:4011 NEXT_PUBLIC_API_MOCKING=false.
- Không còn CategoryClient hay phép tính bộ lọc lặp trong route. Xem kết quả từng ca tại evidence/60-catalog-listing-results/INDEX.md. Công cụ ghi nhãn e2e cho cả JSON từ Vitest, bảy ca trong bảng là unit và component.

## Acceptance criteria: chạy tay

Chromium production ở 390 và 1440 px với fixture. Mở /vi/products và /en/categories/running với minPrice=999999999, xác nhận thông báo rỗng theo locale. Focus nút xoá bộ lọc trong lưới, nhấn Enter, URL mất query, liên kết sản phẩm hiện lại và trang không tràn ngang. Skeleton, retry và trạng thái mờ khi chuyển trang kiểm bằng MSW.

## Đề xuất cho môi trường
