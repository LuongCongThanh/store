# 49-catalog-real-api-acceptance: Nghiệm thu catalog SSR — Spec

|                 |                                                                                                                   |
| --------------- | ----------------------------------------------------------------------------------------------------------------- |
| Ticket          | [49-catalog-real-api-acceptance](../../../docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/spec.md) |
| Linked docs     | Chưa tìm thấy catalog-flow.md trong workspace                                                                     |
| API contract    | scripts/gen-api.mjs pin openapi-v0.9.0                                                                            |
| External status | Sản phẩm trả HTTP 500 khi khảo sát local                                                                          |

## 1. What the ticket does

Nghiệm thu catalog từ bản production với dữ liệu Admin API riêng. Ghi bằng chứng theo tiêu chí, không sửa tính năng.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                                                                            | Owner            | Other service does       | This project does        | Screen / area                  | Mockup |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------------------------ | ------------------------ | ------------------------------ | ------ |
| AC01 | Chỉ Sản phẩm `active` hiện trên Home, Category, listing/search và PDP; `draft`, `archived` và Sản phẩm trong nhánh Category ẩn trả 404 hoặc không xuất hiện (BR-CAT-07, BR-CAT-18). | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | Home, danh sách, tìm kiếm, PDP | —      |
| AC02 | Home hiện năm Sản phẩm mới nhất (hành vi hiện tại); hero/editorial ghi rõ là nội dung Storefront, không do CMS quản lý.                                                             | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | Home                           | —      |
| AC03 | Lọc theo Category gồm cả danh mục con, cháu đang hiển thị (BR-CAT-15); lọc size/màu, sắp xếp, tìm kiếm không phân biệt dấu (BR-CAT-13) và phân trang khớp URL.                      | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | Danh sách, tìm kiếm            | —      |
| AC04 | PDP theo slug: ảnh theo màu (BR-CAT-05), Biến thể, Giá áp dụng = Giá khuyến mãi khi đang hiệu lực (BR-PRC-03), breadcrumb và Sản phẩm liên quan.                                    | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | PDP                            | —      |
| AC05 | Locale vi/en: tên Category dùng bản dịch Anh, thiếu thì fallback Việt (BR-CAT-10).                                                                                                  | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | Category vi/en                 | —      |
| AC06 | Ghi thời gian một thay đổi từ CMS (đổi giá, ẩn Category, `archived`) hiện ra trên từng route; nếu vượt kỳ vọng thì mở Ticket về cache.                                              | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | Toàn bộ catalog                | —      |
| AC07 | Add to Cart vẫn tắt (thuộc [51](../../../docs/supporting/plan/tasks/todo/51-server-cart/spec.md)).                                                                                  | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | PDP                            | —      |
| AC08 | `report.md` có lệnh, môi trường, Contract Version và kết quả từng mục; mục chưa kiểm được ghi rõ, không ghi pass.                                                                   | local (existing) | Cung cấp dữ liệu catalog | Đối chiếu và ghi kết quả | Báo cáo                        | —      |

## 3. API

| API                                                   | New / changed | Request / response change | AC        |
| ----------------------------------------------------- | ------------- | ------------------------- | --------- |
| GET /api/v1/products, /api/v1/products/slug/{slug}    | Không         | Không                     | AC01–AC07 |
| GET /api/v1/categories, /api/v1/sizes, /api/v1/colors | Không         | Không                     | AC01–AC07 |
| Admin API quản lý sản phẩm và danh mục                | Không         | Không                     | AC01–AC06 |

## 4. Screens / modules

Kiểm HTML SSR và sau hydrate tại Home, Products, Category, Search và PDP. Ghi riêng lỗi API, trạng thái rỗng và không tìm thấy.

## 5. Questions and decisions

| #   | AC   | What is unclear            | Options      | Recommendation (bound to the AC) | Decision                                                  | Source (doc / user, date / default: rule) | Long-lived? |
| --- | ---- | -------------------------- | ------------ | -------------------------------- | --------------------------------------------------------- | ----------------------------------------- | ----------- |
| Q1  | AC06 | Dữ liệu nào được cập nhật? | Đọc hoặc ghi | Dùng dữ liệu thử riêng           | Chỉ tạo và cập nhật dữ liệu thử riêng qua Admin API local | Người dùng 2026-12-19                     | no          |
