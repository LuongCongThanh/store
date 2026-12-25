# Ticket retro: 88-footer-mobile-touch-targets

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 1      | pr              | 2026-12-25 → 2026-12-25 | none  |

## Went well

- Chụp Footer và đo link trước khi sửa code, nên có số liệu gốc cho AC03 và thấy ngay link hẹp nhất rộng 39 px.
- Thử cách làm sai (padding trên link inline) để thấy TC-FOOTER-002 đỏ, vì test này xanh sẵn trên code cũ.
- Đo lại với Footer cũ khi thấy trang cuộn ngang ở 320 px: lỗi do header, có từ trước.

## Rework

| #   | What went wrong                                                             | Cost (retries, review rounds, hook blocks, repairs) | Cause                                                                                    | Possible prevention                                                                           |
| --- | --------------------------------------------------------------------------- | --------------------------------------------------- | ---------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| 1   | Ảnh trước và sau lệch 28 px dù giao diện không đổi                          | 1 lần chụp lại cả hai phía                          | Nội dung phía trên Footer còn đổi chiều cao khi tải; nút devtools đè lên góc ảnh         | Ẩn `main` và widget dev khi chụp một component; luôn chụp hai lần trên cùng code để đối chứng |
| 2   | Report vượt giới hạn 10240 ký tự, gate `verify` đỏ                          | 1 lần chạy lại gate                                 | Prettier đệm bảng theo ô dài nhất                                                        | Chạy `check-report` sau khi format và trước gate                                              |
| 3   | `pnpm dev` ghim cổng 3000 trong khi lần chạy chỉ được dùng cổng 21000–21007 | Một wrapper `pnpm` ngoài repo                       | `playwright.config.ts` đổi được URL nhưng lệnh `pnpm dev` không nhận cổng                | Cho lệnh dev server của Playwright lấy cổng từ `PLAYWRIGHT_BASE_URL`                          |
| 4   | Bản ghi verify cũ đi sau khi mở PR                                          | 1 lần chạy lại gate, 1 commit và 1 lượt CI thêm     | Commit ghi số PR sửa `README.md` của plan và `report.md`, hai file nằm trong fingerprint | Sau commit ghi số PR, chạy lại gate `verify` và `check-verification` trước khi push           |

## User corrections

- Không có.

## Waits

- Không có.
