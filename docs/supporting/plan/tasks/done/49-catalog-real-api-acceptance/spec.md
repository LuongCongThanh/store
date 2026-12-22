---
status: done
blocked-by: []
pr: 252
kind: docs
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 49: Nghiệm thu catalog SSR trên API thật

Branch: `docs/49-catalog-real-api-acceptance`

Cross-repo blocked by: —

Work Item: `P1-CAT-SF` trong Phase 1 (workspace `docs/business-implementation/phases/phase-1.md`). Checklist chung: catalog workflow (workspace `docs/business-implementation/catalog-flow.md#acceptance-checklist`).

## Problem Statement

Ticket 45–48 đã nối Home, Category, listing/search và PDP với public catalog của Backend qua SSR. Bằng chứng hiện có là unit/HTTP-level trên dữ liệu fixture. Chưa ai chứng minh một Sản phẩm do CMS tạo và chuyển `active` hiện đúng trên mọi route, còn Sản phẩm `draft`/`archived` và Category ẩn thì không lộ ra.

## Solution

Chạy Storefront ở build production với Backend thật (`openapi-v0.7.0` trở lên), dữ liệu tạo qua API Admin, rồi ghi bằng chứng từng mục Storefront của catalog workflow vào `report.md`. Không thêm tính năng; lỗi tìm thấy được ghi thành Ticket sửa ở repo sở hữu.

## Acceptance criteria

- [ ] Chỉ Sản phẩm `active` hiện trên Home, Category, listing/search và PDP; `draft`, `archived` và Sản phẩm trong nhánh Category ẩn trả 404 hoặc không xuất hiện (BR-CAT-07, BR-CAT-18).
- [ ] Home hiện năm Sản phẩm mới nhất (hành vi hiện tại); hero/editorial ghi rõ là nội dung Storefront, không do CMS quản lý.
- [ ] Lọc theo Category gồm cả danh mục con, cháu đang hiển thị (BR-CAT-15); lọc size/màu, sắp xếp, tìm kiếm không phân biệt dấu (BR-CAT-13) và phân trang khớp URL.
- [ ] PDP theo slug: ảnh theo màu (BR-CAT-05), Biến thể, Giá áp dụng = Giá khuyến mãi khi đang hiệu lực (BR-PRC-03), breadcrumb và Sản phẩm liên quan.
- [ ] Locale vi/en: tên Category dùng bản dịch Anh, thiếu thì fallback Việt (BR-CAT-10).
- [ ] Ghi thời gian một thay đổi từ CMS (đổi giá, ẩn Category, `archived`) hiện ra trên từng route; nếu vượt kỳ vọng thì mở Ticket về cache.
- [ ] Add to Cart vẫn tắt (thuộc [51](../../todo/51-server-cart/spec.md)).
- [ ] `report.md` có lệnh, môi trường, Contract Version và kết quả từng mục; mục chưa kiểm được ghi rõ, không ghi pass.

## Kiểm tra

- `pnpm build` rồi chạy production server trỏ Backend local; Playwright production config cho các route trên.
- Không sửa test cũ; test mới chỉ thêm assertion cho hành vi trên.

## Comments

- 2026-12-20: Ticket được nhận khi còn `todo`. Người dùng duyệt muộn và giữ `review`; không có lượt `ready-for-agent` riêng.
