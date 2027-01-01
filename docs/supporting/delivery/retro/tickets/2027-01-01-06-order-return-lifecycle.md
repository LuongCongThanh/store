# Ticket retro: 06-order-return-lifecycle

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| lite | 1      | pr              | 2027-01-01 → 2027-01-01 | none  |

## Went well

- Đối chiếu spec với be-demo trước khi viết code, nên không xây tiếp luồng trả hàng mà Backend không có.
- Không tự đặt số hotline và link Zalo khi người dùng chưa cung cấp.

## Rework

| #   | What went wrong                             | Cost (retries, review rounds, hook blocks, repairs) | Cause                                            | Possible prevention                                           |
| --- | ------------------------------------------- | --------------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------- |
| 1   | Spec cũ trái mô hình của be-demo            | Viết lại spec                                       | Ticket được viết trước khi be-demo chốt mô hình  | Đối chiếu ticket cũ với be-demo trước khi duyệt               |
| 2   | Gate S1 đỏ vì template literal lồng nhau    | 1 lần chạy lại                                      | Không chạy eslint cho file E2E mới trước gate    | Chạy `lintFiles` cho file mới trước gate                      |
| 3   | Test đơn giao đã lâu có một assert luôn đạt | 1 vòng review                                       | Kiểm sự vắng mặt của chuỗi đã bị xoá khỏi source | Assert nội dung phải hiện, không chỉ nội dung không được hiện |

## User corrections

- Người dùng chốt bỏ luồng tự gửi yêu cầu và để sau số hotline, link Zalo.

## Waits

- Chờ người dùng trả lời hai lần: phạm vi, rồi số hotline và link Zalo.
