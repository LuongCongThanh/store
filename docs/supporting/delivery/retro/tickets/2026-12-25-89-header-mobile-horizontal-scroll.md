# Ticket retro: 89-header-mobile-horizontal-scroll

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 1      | pr              | 2026-12-25 → 2026-12-25 | none  |

## Went well

- Đo mọi viewport, locale và trạng thái đăng nhập trước khi sửa, nên thấy ngay hàng điều hướng ở 768 px cần tối thiểu 745 px và badge `99+` bị cắt chữ.
- Đo lại sau khi sửa dù test đã xanh: thấy link logo bị co hẹp hơn chữ ở 768 px, rồi siết test để bắt được lỗi này.

## Rework

| #   | What went wrong                                          | Cost (retries, review rounds, hook blocks, repairs) | Cause                                                                           | Possible prevention                                                         |
| --- | -------------------------------------------------------- | --------------------------------------------------- | ------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| 1   | Test xanh trong khi chữ logo tràn khỏi link              | 1 lần sửa code và test                              | `min-w-11` thay chiều rộng tối thiểu tự động của flex; test chỉ đo hộp của link | Đo cả phần tử con khi kiểm chồng lấn                                        |
| 2   | Badge `99+` đổi cả ở viewport spec yêu cầu giữ nguyên    | 1 vòng review                                       | Mở rộng phạm vi theo lỗi tìm thấy thay vì theo spec                             | Đối chiếu từng thay đổi với các câu "giữ nguyên" của spec trước khi đóng G1 |
| 3   | `format:check` đỏ hai lần vì file JSON bằng chứng        | 2 lần chạy lại                                      | File ghi ra sau lần chạy Prettier                                               | Chạy Prettier ngay sau mỗi bước ghi bằng chứng                              |
| 4   | Một test có sẵn chỉ xanh nhờ chạy lại khi ghi bằng chứng | 1 lần ghi lại                                       | Ghi E2E song song với `pnpm test`                                               | Ghi bằng chứng E2E khi không có lệnh nặng khác                              |

## User corrections

- none

## Waits

- none
