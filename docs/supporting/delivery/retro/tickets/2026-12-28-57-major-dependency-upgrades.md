# Ticket retro: 57-major-dependency-upgrades

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 3      | pr              | 2026-12-28 → 2026-12-28 | none  |

## Went well

- Thử hai bản nâng npm trong bản sao riêng trước khi hỏi: câu hỏi có số liệu, và lỗi kiểu của Vitest 5 lộ ra trước khi lập plan.
- Viết test form trên resolvers 5 trước, nên bản 7 được so với hành vi thật.

## Rework

| #   | What went wrong                                                                 | Cost (retries, review rounds, hook blocks, repairs) | Cause                                         | Possible prevention                        |
| --- | ------------------------------------------------------------------------------- | --------------------------------------------------- | --------------------------------------------- | ------------------------------------------ |
| 1   | E2E đỏ 2/2 ở lượt đầu                                                           | 1 lần tìm nguyên nhân, 2 lần chạy lại               | Dev server biên dịch nguội, assertion chờ 5 s | Mở trước các route rồi mới chạy Playwright |
| 2   | Phiên dừng khi script đang bỏ tạm `zodResolver`; bảy form ở lại trạng thái hỏng | 1 lần khôi phục                                     | Bước chứng minh test đỏ sửa thẳng source      | Chạy bước đó trong bản sao của repo        |
| 3   | Gate S2 đỏ vì test đã chấp nhận                                                 | 1 lần chạy lại                                      | `commands.testExclude` chưa cấu hình          | Đã thêm vào `delivery.config.json`         |
| 4   | Test mới gọi `userEvent` trực tiếp, không reset store giỏ                       | 1 vòng sửa                                          | Viết test trước khi đọc `testing.md`          | Đọc rule test trước file test đầu tiên     |

## User corrections

- Người dùng chốt một PR thay cho ba, chuyển kiểm artifact sang ticket 87 và chấp nhận một test đỏ ở máy.

## Waits

- Chờ câu trả lời cho ba câu hỏi về phạm vi trước G1.
