---
status: ready-for-agent
blocked-by: []
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 83: Tên danh mục theo ngôn ngữ storefront

Branch: `fix/83-category-english-names`

## Problem Statement

Phát hiện trong [nghiệm thu 49](../../done/49-catalog-real-api-acceptance/report.md) (AC05). API danh mục trả cả `name` và `nameEn`, nhưng mapper `toCategory` chỉ giữ `name`. Vì vậy `/en/categories/ao-thu-49` hiện "Áo thử 49" thay cho "Trial Shirts 49". Breadcrumb và trạng thái không tìm thấy danh mục cũng ghi cứng tiếng Việt.

## Solution

Mapper giữ cả hai tên. Chỗ hiển thị chọn tên theo locale và dùng tên Việt khi thiếu bản dịch. Chuỗi cố định của breadcrumb và trạng thái không tìm thấy chuyển sang next-intl.

## Acceptance criteria

- [ ] BR-CAT-10. Dùng nameEn ở en khi có bản dịch và fallback nameVi khi thiếu. Trang vi dùng tên Việt.
- [ ] Tiêu đề, cây, breadcrumb và thông báo không tìm thấy đúng locale. Giữ nguyên slug và bộ lọc.
- [ ] Kiểm tra HTML server và giao diện sau hydration ở cả hai locale với danh mục có và thiếu bản dịch. Kiểm tra đổi locale khi cache đã có dữ liệu.
