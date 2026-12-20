---
status: review
blocked-by:
  - 59-shop-route-structure
pr: 251
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 60: Một module kết quả danh sách catalog cho `/products` và `/categories/[slug]`

Branch: `fix/60-catalog-listing-results`

Work Item: `P0-FND-SF-LIST` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`).

## Problem Statement

`ProductsClient` (`/products`) và `CategoryClient` (`/categories/[slug]`) cùng gọi `useCatalogListing` rồi mỗi bên tự viết lại phần hiển thị kết quả:

- `hasActiveFilters = Array.from(searchParams.keys()).some((key) => key !== 'category')` chép ở hai nơi.
- Nút "Xoá bộ lọc", trạng thái loading/lỗi/rỗng, phân trang chép ở hai nơi.

Hai bản đã lệch. `ProductsClient` dùng `QueryState`, skeleton, hiệu ứng mờ khi đổi trang và next-intl. `CategoryClient` ghi cứng tiếng Việt ("Đang tải sản phẩm…", "Không thể tải sản phẩm", "Không tìm thấy sản phẩm nào", "Xoá bộ lọc"), nên `/en/categories/*` hiện chữ tiếng Việt, và không có skeleton hay nút thử lại. Cả hai đều chưa có test.

## Solution

- `(shop)/products/_lib/components/listing/CatalogListingResults.tsx`: tự gọi `useCatalogListing(categorySlug?)`, render `QueryState` + skeleton + lưới (mờ khi `isPlaceholderData`) + trạng thái rỗng có "Xoá bộ lọc" khi đang lọc + phân trang, theo bản `ProductsClient` hiện tại. Interface: `categorySlug?` và `header?: (total: number) => ReactNode` để `/products` vẫn hiện số kết quả mà không gọi hook lần hai.
- `(shop)/products/_lib/utils/catalogUrlState.ts`: thêm hàm thuần `hasActiveFilters(searchParams)`; chỉ module mới dùng.
- `ProductsClient` chỉ còn tiêu đề trang và truyền `header`. `CategoryPageClient` (breadcrumb) render thẳng `CatalogListingResults`. Xoá `CategoryClient`.

## Acceptance criteria

- [ ] `/categories/[slug]` có skeleton, nút thử lại khi lỗi, hiệu ứng mờ khi đổi trang, giống `/products`.
- [ ] `/en/categories/*` không còn chữ tiếng Việt ở loading/lỗi/rỗng/xoá lọc.
- [ ] Không còn biểu thức `hasActiveFilters` chép tay trong route; `CategoryClient.tsx` đã xoá.
- [ ] Test `CatalogListingResults` dùng hook thật và MSW (theo mẫu `checkout-flow.test`, `AddressesClient.test`): loading, lỗi + thử lại, rỗng không lọc (không có nút), rỗng có lọc (có nút, bấm xong về URL không query), phân trang ghi `?page=` vào URL, `header` nhận đúng `total`, một ca locale `en`.
- [ ] Unit test `hasActiveFilters`: không query, chỉ `category`, có `page`/`sort`/giá.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, boundary check xanh.

## Kiểm tra

- `pnpm lint && pnpm typecheck && pnpm test && pnpm format:check`
- Mở `/vi/products`, `/en/categories/<slug>` có và không có bộ lọc.

## Ghi chú/rủi ro

- `?page=` vẫn tính là "đang lọc" như cả hai bản hiện tại; giữ nguyên hành vi này.

## Comments

- 2026-12-20: Ticket được nhận khi còn `todo`. Người dùng duyệt muộn và giữ `review`; không có lượt `ready-for-agent` riêng.
