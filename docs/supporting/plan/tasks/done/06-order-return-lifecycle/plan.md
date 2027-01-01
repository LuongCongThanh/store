# Plan 06: Hướng dẫn đổi trả ở chi tiết đơn

Branch: `feature/06-order-return-lifecycle` (từ `dev`). Một PR, không breaking change với Backend.

## Phạm vi

- `orders/_lib`: `OrderDetailClient`, `OrderStatusBadge`, `orders.ts`, `order-transitions.ts`, `order.schema.ts`; xoá `useRequestReturn` và test của nó.
- `src/shared/api/endpoints.ts`, `src/testing/msw/mocks/`: bỏ endpoint và handler trả hàng.
- `src/lang/vi/order.json`, `src/lang/en/order.json`: bỏ nhãn và thông báo cũ, thêm hướng dẫn.
- `GLOSSARY.md`, `docs/canonical/testing/traceability.md`, `docs/supporting/plan/README.md`.
- Không làm: các chữ tiếng Việt viết cứng khác ở chi tiết đơn, chuyển sang API thật (ticket 53), tiến độ và kết quả đổi trả, số hotline và link Zalo.

## Seams kiểm thử

- `OrderDetailClient.test.tsx` với MSW: hướng dẫn theo trạng thái, theo ngôn ngữ, đơn giao đã lâu.
- `OrderStatusBadge.test.tsx`: tập nhãn đúng bằng tập trạng thái ở cả hai ngôn ngữ.
- `e2e/orders.spec.ts`: hướng dẫn trên trình duyệt ở `vi` và `en`, viewport điện thoại, không có nút tự gửi.
- `order-transitions.test.ts`, `order-lifecycle.test.tsx`: luật huỷ đơn giữ nguyên.

## Các bước

1. [x] Test hướng dẫn đỏ, thêm hướng dẫn, test xanh (AC 1).
2. [x] Bỏ luồng tự gửi, hai trạng thái, endpoint, handler, nội dung chữ và test của chúng (AC 2).
3. [x] Kiểm giao diện theo `fashion-storefront-ui-director`: desktop, mobile, focus, hai ngôn ngữ; loading và lỗi giữ nguyên.
4. [x] Chạy gate: `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test`, `pnpm build:ci`.

## Rủi ro

- Ticket 53 cũng sửa `orders/_lib`; thay đổi ở đây chỉ bỏ phần trả hàng và thêm một đoạn hướng dẫn.
- Hướng dẫn nhắc hotline và Zalo nhưng chưa có số và link; người dùng đã chọn bổ sung sau.
