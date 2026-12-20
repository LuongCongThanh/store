---
status: todo
blocked-by: []
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Tên danh mục theo ngôn ngữ storefront

Phát hiện trong [nghiệm thu 49](../49-catalog-real-api-acceptance/report.md). Trang tiếng Anh hiện tên Việt dù API trả nameEn. Mapper toCategory chỉ giữ name. Breadcrumb và trạng thái không tìm thấy danh mục cũng đang ghi cứng tiếng Việt.

## Acceptance criteria

- [ ] BR-CAT-10. Dùng nameEn ở en khi có bản dịch và fallback nameVi khi thiếu. Trang vi dùng tên Việt.
- [ ] Tiêu đề, cây, breadcrumb và thông báo không tìm thấy đúng locale. Giữ nguyên slug và bộ lọc.
- [ ] Kiểm tra HTML server và giao diện sau hydration ở cả hai locale với danh mục có và thiếu bản dịch. Kiểm tra đổi locale khi cache đã có dữ liệu.
