---
status: done
blocked-by: []
pr: 293
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes:
---

# Spec 06: Hướng dẫn đổi trả ở chi tiết đơn

Branch: `feature/06-order-return-lifecycle`

## Problem Statement

Chi tiết đơn có nút "Yêu cầu trả hàng" chạy trên MSW và hai trạng thái đơn `RETURN_REQUESTED`, `RETURNED`. Backend không có những thứ này: trong be-demo, đổi trả là đối tượng riêng của module `refunds-returns`, không phải trạng thái đơn. Ở MVP, khách liên hệ qua hotline hoặc Zalo và Quản lý shop ghi nhận yêu cầu (BR-RET-04, BR-RET-01.3). Contract `openapi-v0.24.0` không có endpoint đổi trả cho khách và chi tiết đơn không có thời điểm giao.

## Solution

Bỏ luồng khách tự gửi yêu cầu trên website. Đơn Đã giao hiện hướng dẫn liên hệ cửa hàng để đổi trả, kèm chính sách 7 ngày dưới dạng câu chữ. Cửa hàng kiểm tra thời hạn khi khách liên hệ.

## Acceptance criteria

- Chi tiết đơn ở trạng thái Đã giao hiện hướng dẫn liên hệ cửa hàng qua hotline hoặc Zalo để đổi trả trong 7 ngày kể từ khi giao, đúng ngôn ngữ ở `vi` và `en`. Website không tự tính hạn: đơn giao đã lâu vẫn hiện cùng hướng dẫn. Đơn ở trạng thái khác không hiện hướng dẫn này.
- Storefront không còn nút gửi yêu cầu trả hàng, trạng thái đơn `RETURN_REQUESTED` và `RETURNED`, hay endpoint, MSW handler và nội dung chữ chỉ phục vụ luồng đó.

## Kiểm thử dự kiến

- Test component của chi tiết đơn: đơn Đã giao (mới giao và giao đã lâu), từng trạng thái khác, hai ngôn ngữ.
- Test nhãn trạng thái và test vòng đời đơn hiện có, sau khi bỏ hai trạng thái và luồng trả hàng.

## Ngoài phạm vi

- Số hotline và link Zalo bấm được trong hướng dẫn: người dùng để sau, làm khi cửa hàng cung cấp giá trị.
- Hiển thị tiến độ, kết quả và lịch sử đổi trả: ticket sau, khi be-demo có API cho khách.
- Chuyển module `orders` sang API thật: [53](../../todo/53-order-history-cancel/spec.md).
- Hoàn tiền và giao diện xử lý phía cửa hàng.

## Comments

- 2026-12-23: Giữ `todo`. Spec mâu thuẫn với be-demo: Đổi trả là đối tượng riêng của module `refunds-returns`, không phải trạng thái đơn (`RETURN_REQUESTED`/`RETURNED` không có trong vòng đời đơn); MVP nhận yêu cầu qua hotline hoặc Zalo và Quản lý shop ghi nhận (BR-RET-04, BR-RET-01.3); chấp nhận theo từng dòng (BR-RET-08). Contract `openapi-v0.22.2` chưa có endpoint Đổi trả. Người dùng chốt lấy mô hình be-demo làm chuẩn; viết lại spec này và mục Trả hàng của `GLOSSARY.md` bằng `storefront-workflow`.
- 2027-01-01: Người dùng chốt: làm theo mô hình be-demo, bỏ nút tự gửi và hiện hướng dẫn liên hệ cửa hàng ở đơn Đã giao; ghi 7 ngày như câu chính sách, website không tự tính hạn; tiến độ và kết quả để ticket sau. Người dùng cho phép viết lại spec này và mục Trả hàng của `GLOSSARY.md`, chuyển `ready-for-agent` rồi triển khai. Người dùng sẽ cung cấp số hotline và link Zalo; giá trị chưa có trong câu trả lời.
- 2027-01-01: Người dùng trả lời để sau số hotline và link Zalo. Bỏ tiêu chí "hiện số hotline và link Zalo" khỏi ticket này; hướng dẫn chỉ nêu kênh liên hệ bằng chữ.
