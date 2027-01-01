# Review Spec

Code sản phẩm đáp ứng cả hai AC, không có hành vi ngoài yêu cầu. Chỉ đọc, không chạy test. Số dòng theo bản trước khi sửa.

- AC01: `OrderDetailClient.test.tsx:78-79` (tiêu đề và câu chính sách, vi và en), `:86-87` (đơn 1001 giao lâu), `:95` (5 trạng thái khác); `e2e/orders.spec.ts:22-23`.
- AC02: `OrderDetailClient.test.tsx:62` (không có button), `e2e/orders.spec.ts:24` (0 button trong main), `OrderStatusBadge.test.tsx:51-52` (khoá nhãn). Endpoint và MSW handler: xác nhận bằng diff và tìm kiếm.

Phát hiện:

- P1: thiếu ca đơn mới giao; fixture giữ `delivered_at: null`.
- P2: TC-RET-002 chỉ kiểm tiêu đề, chưa kiểm câu chính sách.
- P3: không test nào kiểm `OrderStatusSchema` lúc chạy.
- P4: `traceability.md:32` ghi PASS trước khi chạy gate; cần xác nhận bằng kết quả chạy.

Không còn dấu vết luồng cũ trong `src`, `e2e` và tài liệu hiện trạng.
