# 60-catalog-listing-results

Nguồn `docs/supporting/plan/tasks/todo/60-catalog-listing-results/spec.md` · 22573fa16dd8 · full.

## 1. What the ticket does

Dùng cùng một module trình bày kết quả cho danh sách sản phẩm và danh mục, giữ hook và API hiện tại.

## 2. AC table

| AC   | Short text                                                                                                                                                                                                                                                                                             | Owner | Other service does | This project does | Screen / area | Mockup |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----- | ------------------ | ----------------- | ------------- | ------ |
| AC01 | `/categories/[slug]` có skeleton, nút thử lại khi lỗi, hiệu ứng mờ khi đổi trang, giống `/products`.                                                                                                                                                                                                   | local | —                  | Dùng QueryState   | Catalog       | —      |
| AC02 | `/en/categories/*` không còn chữ tiếng Việt ở loading/lỗi/rỗng/xoá lọc.                                                                                                                                                                                                                                | local | —                  | Dùng next-intl    | Catalog       | —      |
| AC03 | Không còn biểu thức `hasActiveFilters` chép tay trong route; `CategoryClient.tsx` đã xoá.                                                                                                                                                                                                              | local | —                  | Tách helper       | Catalog       | —      |
| AC04 | Test `CatalogListingResults` dùng hook thật và MSW (theo mẫu `checkout-flow.test`, `AddressesClient.test`): loading, lỗi + thử lại, rỗng không lọc (không có nút), rỗng có lọc (có nút, bấm xong về URL không query), phân trang ghi `?page=` vào URL, `header` nhận đúng `total`, một ca locale `en`. | local | —                  | Kiểm tra MSW      | Catalog       | —      |
| AC05 | Unit test `hasActiveFilters`: không query, chỉ `category`, có `page`/`sort`/giá.                                                                                                                                                                                                                       | local | —                  | Kiểm tra URL      | Catalog       | —      |
| AC06 | `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, boundary check xanh.                                                                                                                                                                                                                  | local | —                  | Chạy gate         | Catalog       | —      |

## 3. API

Giữ nguyên GET /api/v1/products và GET /api/v1/categories.

## 4. Screens / modules

ProductsClient, CategoryPageClient, CatalogListingResults và catalogUrlState.

## 5. Questions and decisions

| #   | AC   | What is unclear      | Options                      | Recommendation  | Decision  | Source                  | Long-lived? |
| --- | ---- | -------------------- | ---------------------------- | --------------- | --------- | ----------------------- | ----------- |
| Q1  | AC05 | page có phải bộ lọc? | Có hoặc không                | Giữ hành vi cũ  | Có        | Spec 60, ghi chú        | no          |
| Q2  | AC04 | Khi chưa có tổng số  | Ẩn cả tiêu đề hoặc chỉ ẩn số | Duy trì tiêu đề | Chỉ ẩn số | ProductsClient hiện tại | no          |

## 7. Source change history

Chưa thay đổi.
