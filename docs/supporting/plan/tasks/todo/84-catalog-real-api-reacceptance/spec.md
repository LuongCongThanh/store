---
status: todo
blocked-by: []
pr:
kind: docs
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 84: Nghiệm thu lại catalog SSR khi kho ảnh hoạt động

Branch: `docs/84-catalog-real-api-reacceptance`

Cross-repo blocked by: kho ảnh be-demo (presign trả 503 "Image storage is not configured")

## Problem Statement

[Nghiệm thu 49](../../done/49-catalog-real-api-acceptance/report.md) đóng khi PR đã merge, nhưng AC01, AC03, AC04 và AC06 chưa có bằng chứng. Backend đòi ba ảnh khi kích hoạt Sản phẩm (400), còn presign ảnh trả 503, nên chưa tạo được Sản phẩm `active` riêng để kiểm. AC05 lỗi thật và được sửa ở [83](../../done/83-category-english-names/spec.md).

## Solution

Khi môi trường local có kho ảnh, tạo bộ dữ liệu riêng rồi kiểm lại bốn mục còn thiếu trên API thật. Ticket này chỉ ghi bằng chứng, không sửa code. Lỗi tìm thấy thì mở ticket mới.

## Acceptance criteria

- [ ] Bộ dữ liệu riêng có hơn 12 Sản phẩm, tên có dấu, ảnh theo màu và Giá khuyến mãi đang hiệu lực; Sản phẩm `draft`, `archived` và một nhánh Category ẩn.
- [ ] AC01 của 49: chỉ Sản phẩm `active` hiện trên Home, Category, listing/search và PDP; `draft`, `archived` và Sản phẩm trong nhánh Category ẩn trả 404 hoặc không xuất hiện (BR-CAT-07, BR-CAT-18).
- [ ] AC03 của 49: lọc theo Category gồm cả danh mục con, cháu đang hiển thị (BR-CAT-15); lọc size/màu, sắp xếp, tìm kiếm không phân biệt dấu (BR-CAT-13) và phân trang khớp URL.
- [ ] AC04 của 49: PDP theo slug có ảnh theo màu (BR-CAT-05), Biến thể, Giá áp dụng = Giá khuyến mãi khi đang hiệu lực (BR-PRC-03), breadcrumb và Sản phẩm liên quan.
- [ ] AC06 của 49: ghi thời gian một thay đổi từ CMS (đổi giá, ẩn Category, `archived`) hiện ra trên từng route; nếu vượt kỳ vọng thì mở Ticket về cache.
- [ ] `report.md` có lệnh, môi trường, Contract Version và kết quả từng mục; mục chưa kiểm được ghi rõ, không ghi pass.

## Comments

- 2026-12-23: Tạo từ lưu ý ở báo cáo [ticket-status-2026-12-22](../../../../delivery/ticket-status-2026-12-22.md). Giữ `todo` đến khi kho ảnh be-demo hoạt động.
