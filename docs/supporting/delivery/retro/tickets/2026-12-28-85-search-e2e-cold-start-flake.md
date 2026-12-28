# Ticket retro: 85-search-e2e-cold-start-flake

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 1      | pr              | 2026-12-28 → 2026-12-28 | none  |

## Went well

- Chạy lại spec trên dev server nguội trước khi tin giả thuyết của ticket: log cho thấy phím Enter đã được nhận, nên không viết phần chờ hydrate.
- Tái hiện lỗi JSON bằng cách mở route song song và ghi log mỗi lần đọc manifest: 2/2 lượt, không cần trình duyệt.

## Rework

| #   | What went wrong                                       | Cost (retries, review rounds, hook blocks, repairs) | Cause                                       | Possible prevention                                          |
| --- | ----------------------------------------------------- | --------------------------------------------------- | ------------------------------------------- | ------------------------------------------------------------ |
| 1   | Bốn lượt chạy cả bốn spec mà không gặp lỗi JSON       | khoảng 8 phút                                       | Lặp trước khi đọc mã Next                   | Đọc mã tìm nơi `JSON.parse` trước, rồi mới viết phép thử hẹp |
| 2   | `pnpm build` đỏ vì worktree mới thiếu biến môi trường | 5 lượt phải chạy lại                                | Không dùng `scripts/ci-env.ts build` từ đầu | Đọc mục CI environment của skill trước khi build             |
| 3   | Gate S1 đỏ vì plan thiếu file ticket và chỉ mục       | 1 lần chạy lại                                      | Plan chỉ kê file code                       | Kê cả `spec.md`, `plan.md` và chỉ mục khi lập plan           |
| 4   | `commit-msg` chặn vì dòng dài hơn 100 ký tự           | 1 lần hook chặn                                     | Không đếm độ dài dòng                       | Xuống dòng ở 95 ký tự                                        |

## User corrections

Không có.

## Waits

- Chờ CI của việc khác xong rồi mới chạy E2E, vì chung một máy.
