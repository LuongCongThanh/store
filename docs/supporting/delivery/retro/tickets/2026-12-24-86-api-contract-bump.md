# Ticket retro: 86-api-contract-bump

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 2      | pr              | 2026-12-24 → 2026-12-24 | none  |

## Went well

- So sánh từng operation của `ENDPOINTS.contract` giữa `v0.22.2`, `v0.23.0` và `v0.24.0` trước khi pin. Nhờ vậy người dùng chọn bản mới nhất mà không phải mở thêm ticket nâng pin cho 51–53.
- Viết test hook theo bảng quyết định chọn màu × ảnh riêng × ảnh chung: thấy rõ test nào đỏ trước khi sửa (002, 004, 006) và test nào chỉ chốt hành vi cũ (003, 005).

## Rework

| #   | What went wrong                                                 | Cost (retries, review rounds, hook blocks, repairs)            | Cause                                                                                                              | Possible prevention                                                                                     |
| --- | --------------------------------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| 1   | E2E 4 worker đỏ ngẫu nhiên ở gate S1 và final                   | 3 lần chạy gate, 1 worktree `dev` để chứng minh có từ trước    | Dev server biên dịch nguội khi nhiều worker gọi cùng lúc (gotcha đã có nhưng ghi hẹp: chỉ `search`, chỉ sau build) | Chạy gate với `CI=true` ngay từ đầu; gotcha `e2e.md` đã mở rộng                                         |
| 2   | `docs:check` đỏ vì `test-results/` còn lại sau E2E              | 1 lần chạy gate                                                | Thư mục không bị gitignore và E2E để lại                                                                           | Xoá `test-results`/`playwright-report` trước gate (đã có trong gotcha từ ticket 83, nhưng chưa áp ngay) |
| 3   | `format:check` không có trong gate; artifact ticket chưa format | 1 vòng review, phải rút gọn spec/plan vì padding bảng vượt cap | Gate `verify` không chạy `pnpm format:check` dù AC06 và CI cần                                                     | Thêm `format:check` vào gate của dự án, hoặc chạy prettier cho artifact trước `check-ac-trace`          |
| 4   | Test mapper mới dùng `as unknown as` theo mẫu cũ trong file     | 1 finding should-fix                                           | Chép cách viết sẵn có thay vì đọc rule strict-style                                                                | Builder DTO có kiểu cho test mapper (đã thêm; 6 chỗ cũ còn là nợ)                                       |
| 5   | Fixture ảnh thiếu trường bắt buộc, `tsc` đỏ                     | 1 lần sửa                                                      | Viết literal thay vì lấy hình dạng từ DTO sinh ra                                                                  | Helper `productImage` theo `ImageResponseDto`                                                           |

## User corrections

- Q1: pin `openapi-v0.24.0` thay vì `v0.22.2` như yêu cầu ban đầu.
- Q6: chạy AC05 trên be-demo đang chạy ở :8080 (contract `v0.22.2`), không dựng be-demo theo tag.
- Q7: chấp nhận E2E flaky khi chạy song song, ghi vào report.

## Waits

- Ba lần hỏi người dùng (Q1, Q6–Q7, G2); không có yêu cầu gửi bên ngoài.
