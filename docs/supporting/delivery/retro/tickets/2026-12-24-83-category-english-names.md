# Ticket retro: 83-category-english-names

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 2      | pr              | 2026-12-24 → 2026-12-24 | none  |

## Went well

- Chọn tên theo locale bằng `select` của TanStack Query: cache không có locale, nên đổi locale không gọi lại API và mọi nơi đọc cây đổi theo mà không phải sửa từng component.
- Test mới đỏ trước khi sửa code ở cả hai slice; review hai trục không có lỗi nặng.

## Rework

| #   | What went wrong                                                                          | Cost (retries, review rounds, hook blocks, repairs)   | Cause                                                                                          | Possible prevention                                                           |
| --- | ---------------------------------------------------------------------------------------- | ----------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| 1   | E2E hết giờ hàng loạt với lỗi `Unexpected end of JSON input`                             | 3 lần ghi bằng chứng, 2 lần chạy lại gate `review-r1` | Nhiều worker gọi dev server đang biên dịch nguội, nhất là ngay sau `pnpm build`                | Chạy gate và ghi bằng chứng với `CI=1` hoặc `--workers=1`, như CI             |
| 2   | `docs:check` đỏ vì `test-results/` và evidence chưa format                               | 2 lần chạy lại gate                                   | `docs:check` quét cả thư mục `test-results/` bị gitignore; evidence mới sinh chưa qua Prettier | Xoá `test-results/` và chạy `prettier --write evidence/<KEY>/` trước mỗi gate |
| 3   | TC-CAT-009 đầu tiên tìm `<h1>` trong HTML server                                         | 1 lần viết lại test, quyết định Q7                    | Trang danh mục stream qua Suspense nên HTML đầu chỉ có fallback                                | Đọc cách trang render (Suspense, streaming) trước khi viết test HTML server   |
| 4   | Spec vượt giới hạn 8192 ký tự                                                            | 1 lần chạy lại gate verify                            | Thêm Q6, Q7 dài                                                                                | Viết dòng quyết định ngắn ngay từ đầu                                         |
| 5   | Review: format `genderOptions` lọt vào diff, fixture mapper yếu, E2E chỉ kiểm URL bộ lọc | 1 vòng sửa                                            | Script sửa JSON viết lại khối không liên quan; fixture dùng `name === nameVi`                  | Sửa JSON bằng thay chuỗi đúng chỗ; fixture cho trường cũ khác trường mới      |

## User corrections

- Cho phép dừng dev server của người dùng (PID 5604) đang giữ cổng 3000.

## Waits

- Chờ người dùng cho phép dừng dev server trên cổng 3000.
