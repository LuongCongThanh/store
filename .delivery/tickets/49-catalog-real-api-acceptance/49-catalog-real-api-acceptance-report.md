# 49-catalog-real-api-acceptance — Report

|         |                                                                            |
| ------- | -------------------------------------------------------------------------- |
| Ticket  | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` |
| Code    | `docs/49-catalog-real-api-acceptance`                                      |
| Date    | 2026-12-20                                                                 |
| Mode    | full                                                                       |
| Results | 59/59 Vitest, 3/3 smoke và 2/2 Chromium bổ sung                            |

## 1. Summary

Smoke test đã qua khi chạy lại. AC02, AC07 và AC08 đạt. Bốn ca thiếu dữ liệu, AC05 lỗi đã ghi ở 83.

## 2. Results per AC

| AC   | Short text                                   | Tests                               | Data           | Result    | Evidence |
| ---- | -------------------------------------------- | ----------------------------------- | -------------- | --------- | -------- |
| AC01 | Draft và archived 404, thiếu active nhánh ẩn | GET slug ao-thu-sf49                | localhost:8080 | ⏸ blocked | §3       |
| AC02 | Năm link đúng thứ tự                         | TC-CAT-002 L3–8                     | localhost:8080 | ✅        | INDEX.md |
| AC03 | Thiếu dữ liệu cây và tìm không dấu           | Chromium, API products              | localhost:8080 | ⏸ blocked | §3       |
| AC04 | Chưa có ảnh theo màu hoặc khuyến mãi         | PDP classic-cotton-t-shirt          | localhost:8080 | ⏸ blocked | §3       |
| AC05 | Tên en sai                                   | /en/categories/ao-thu-49, ticket 83 | localhost:8080 | ❌ 83     | §3       |
| AC06 | Chưa đo đủ cache từng trang                  | PATCH isVisible và GET categories   | localhost:8080 | ⏸ blocked | §3       |
| AC07 | Nút disabled sau chọn biến thể               | TC-CAT-007 L10–17                   | localhost:8080 | ✅        | INDEX.md |
| AC08 | Báo cáo môi trường và kết quả                | report.md và pnpm docs:check        | localhost:8080 | ✅        | INDEX.md |

Evidence index: `evidence/49-catalog-real-api-acceptance/INDEX.md`. Look first: `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md`.

### Verification

`.delivery/49-catalog-real-api-acceptance/logs/gate/verify/summary.md` và `.delivery/49-catalog-real-api-acceptance/verification.json`. Chạy Playwright thật riêng. TC-CAT-002 và 007 dùng script tạm. Không tính kiểm tra tài liệu là kiểm tra API.

## 3. External requests

AC01, AC03, AC04, AC06 chờ kho ảnh và dữ liệu riêng ở be-demo. AC05 chờ sửa 83. Chi tiết và cách kiểm lại trong report.md của tracker. Chưa gửi thông báo bên ngoài.

## 4. Code review

Chế độ main. Hai lượt độc lập không hoàn tất. Đã đọc riêng quy ước và tiêu chí trong cùng phiên.

### 4.1 Standards

Kiểm tra đường dẫn, import, ownership, tracker và test. Không còn vi phạm đã xác minh trong thay đổi.

### 4.2 Spec

Smoke test đã qua khi chạy lại. AC02, AC07 và AC08 đạt. Bốn ca thiếu dữ liệu, AC05 lỗi đã ghi ở 83.

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome       | Enough? | Notes                                        |
| ---- | ----------------------------------- | ------- | -------------------------------------------- |
| AC01 | GET slug ao-thu-sf49                | Chưa    | Draft và archived 404, thiếu active nhánh ẩn |
| AC02 | TC-CAT-002 L3–8                     | Có      | Năm link đúng thứ tự                         |
| AC03 | Chromium, API products              | Chưa    | Thiếu dữ liệu cây và tìm không dấu           |
| AC04 | PDP classic-cotton-t-shirt          | Chưa    | Chưa có ảnh theo màu hoặc khuyến mãi         |
| AC05 | /en/categories/ao-thu-49, ticket 83 | Chưa    | Tên en sai                                   |
| AC06 | PATCH isVisible và GET categories   | Chưa    | Chưa đo đủ cache từng trang                  |
| AC07 | TC-CAT-007 L10–17                   | Có      | Nút disabled sau chọn biến thể               |
| AC08 | report.md và pnpm docs:check        | Có      | Báo cáo môi trường và kết quả                |

### 4.4 Scope

check-scope qua. Không sửa src/shared hay hợp đồng API.

### 4.5 Requested changes

Cấu hình delivery theo mẫu đã duyệt, giữ Husky. Kiểm tra dt onboard --verify.

## 5. Risks and open items

Thiếu kho ảnh và dữ liệu khuyến mãi. Theo dõi lỗi ngôn ngữ tại 83.

## 6. Data left on shared environments

Ngày 20/12/2026 tạo ba danh mục và một sản phẩm có SKU SF49-M-BLK. Gốc đã ẩn, sản phẩm đã lưu trữ.

## 7. Re-run

```bash
E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend
```
