---
status: todo
blocked-by: [50-auth-session-real-api]
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 51: Giỏ hàng server và Add to Cart

Branch: `feature/51-server-cart`

Cross-repo blocked by: — (be-demo#66 đã `done`; pin Contract Version từ `openapi-v0.10.0` trở lên, Storefront đang pin `openapi-v0.9.0`)

Work Item: `P2-CRT-SF` trong Phase 2 (workspace `docs/business-implementation/phases/phase-2.md`). Hành trình: J1, J4 trong critical journeys (workspace `docs/testing/critical-journeys.md`).

## Problem Statement

Giỏ hàng đang là state phía client qua MSW và nút Add to Cart trên PDP đang tắt. Nghiệp vụ yêu cầu giỏ lưu ở server cho cả Khách vãng lai và Khách hàng (BR-CRT-01), gộp khi đăng nhập (BR-CRT-03) và giá luôn là Giá áp dụng hiện tại (BR-CRT-04). Backend đã có `cart`, `cart/me` và `cart/merge` (be-demo task 26) nhưng chưa có trong contract đang pin.

## Solution

Chuyển module `cart` sang endpoint thật: giỏ Khách vãng lai theo header `X-Cart-Session` do Backend cấp (quyết định 2026-12-01: giữ header, Backend ghi nó vào contract ở be-demo#66), lưu ở phía trình duyệt, giỏ Khách hàng theo `cart/me`, gộp sau đăng nhập. Bật Add to Cart trên PDP theo khả năng bán do Backend trả về. Storefront không tự tính tồn kho hay giá.

## Acceptance criteria

- [ ] Khách vãng lai thêm, sửa số lượng, xoá Biến thể; giỏ còn sau khi tải lại trang và đóng trình duyệt (giá trị `X-Cart-Session` được lưu và gửi lại), hết hạn theo Backend (BR-CRT-02).
- [ ] Khách hàng thấy cùng giỏ trên nhiều thiết bị.
- [ ] Đăng nhập khi đang có giỏ vãng lai: gọi merge một lần; Biến thể trùng cộng dồn nhưng không vượt Số lượng bán được (BR-CRT-03, J4).
- [ ] Giới hạn 10 mỗi Biến thể (BR-CRT-05) và lỗi vượt Số lượng bán được hiện thông báo rõ, theo lỗi Backend.
- [ ] Giá trong giỏ là Giá áp dụng hiện tại; khi giá đổi so với lúc thêm, hiện thông báo (BR-CRT-04).
- [ ] Add to Cart chỉ bật khi đã chọn đủ size và màu; Biến thể hết hàng không thêm được (BR-CAT-08). Cách hiển thị nhãn hết hàng theo quyết định "PDP availability UX" trong release gates của workspace.
- [ ] Wishlist giữ nguyên hành vi local, không đổi trong ticket này.
- [ ] Không còn MSW trong luồng giỏ khi chạy build production.
- [ ] Path của Endpoint mới thêm vào `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; hàm gọi API và mapper mới nằm trong `_lib/api/` của route sở hữu domain, schema Cart dùng chung với Checkout trong `src/shared/api/schemas/`; form schema và helper chỉ giao diện dùng nằm trong `_lib` của route hoặc `src/shared` ([ADR 0004](../../../../../canonical/adr/0004-backend-code-shared-or-module.md), [ADR 0005](../../../../../canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md)). Nhóm path cũ của luồng trong `ENDPOINTS` và handler MSW của nó bị xoá khi không còn caller. Xoá endpoint và zod schema cũ của luồng khi không còn caller; luồng cuối cùng bỏ axios xoá luôn `src/shared/api/legacy/http.ts`.

## Kiểm tra

- `pnpm gen:api`, `pnpm typecheck`, `pnpm test`, `pnpm build`.
- Playwright với Backend local: thêm giỏ vãng lai → đăng nhập → giỏ gộp đúng số lượng.
