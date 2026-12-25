---
status: todo
blocked-by: [50-auth-session-real-api, 86-api-contract-bump]
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 53: Lịch sử đơn và huỷ đơn của Khách hàng

Branch: `feature/53-order-history-cancel`

Cross-repo blocked by: — (be-demo task 30 đã `done`; pin Contract Version từ `openapi-v0.19.0` trở lên, [86](../../done/86-api-contract-bump/spec.md) pin `openapi-v0.24.0`)

Work Item: `P2-ORD-SF` trong Phase 2 (workspace `docs/business-implementation/phases/phase-2.md`). Hành trình: J7 trong critical journeys (workspace `docs/testing/critical-journeys.md`).

## Problem Statement

Lịch sử đơn và chi tiết đơn đang chạy qua MSW. ADR 0027 của be-demo bỏ mọi cách xem đơn không cần Tài khoản: không còn cửa sổ 30 phút sau khi đặt, không còn tra cứu bằng Mã đơn + số điện thoại. Mọi Đơn hàng mới thuộc đúng một Khách hàng. Từ `openapi-v0.19.0` (be-demo task 30), Backend có `GET /api/v1/me/orders` (`page`, `limit`, `status?`), `GET /api/v1/orders/{code}` và `POST /api/v1/orders/{code}/cancel`, đều cần Bearer. Đơn của Tài khoản khác, Đơn hàng lịch sử chưa gắn Tài khoản và Mã đơn không có đều trả cùng một 404.

Người mua tự huỷ được đơn COD khi đơn đang Chờ xác nhận (`PLACED`) hoặc Đã xác nhận (`CONFIRMED`), không cần lý do (US-403, BR-ORD-05); từ Đang đóng gói (`PACKING`) trở đi thì không. Huỷ thành công thì Backend trả tồn kho và lượt Voucher; huỷ lặp lại hoặc đồng thời nhận 409 `code: invalid_transition`. Response chi tiết đơn không có cờ "được huỷ", nên Storefront suy từ `status` và `paymentMethod`.

## Solution

Chuyển module `orders` sang endpoint thật qua client của [54](../../done/54-api-client-foundation/spec.md). Trang `/orders` và `/orders/[id]` (segment là Mã đơn) đã nằm trong `(shop)/(protected)/`. Trạng thái đơn lấy từ Backend; nút huỷ hiện theo bảng chuyển trạng thái của Backend (T7) trong `orders/_lib/api/order-transitions.ts`.

## Acceptance criteria

- [ ] Khách hàng xem danh sách đơn của mình qua `GET /me/orders`, có phân trang và lọc theo trạng thái; chi tiết Dòng đơn theo bản chụp lúc đặt (BR-ORD-02); đổi catalog không đổi đơn đã mua.
- [ ] Khách hàng B mở `/orders/<Mã đơn của A>` thấy trang không tìm thấy, không lộ dữ liệu (404, J7). Mã đơn không có và Đơn hàng lịch sử chưa gắn Tài khoản cũng hiện cùng trang đó.
- [ ] Đơn COD ở Chờ xác nhận hoặc Đã xác nhận có nút huỷ; bấm thì hiện hộp xác nhận, không hỏi lý do, rồi gọi `POST /orders/{code}/cancel`. Thành công thì chi tiết và danh sách đơn hiện trạng thái Đã huỷ.
- [ ] Từ Đang đóng gói trở đi không có nút huỷ; trang chi tiết hiện hướng dẫn liên hệ hotline (US-403 AC2).
- [ ] Huỷ nhận 409 `invalid_transition` thì tải lại đơn và hiện thông báo "đơn không còn huỷ được" theo locale; 404 thì hiện trang không tìm thấy.
- [ ] Nhãn trạng thái đơn theo locale (dùng kết quả của [04](../../done/04-order-status-badge-i18n/spec.md)).
- [ ] Không còn route, MSW handler hay text nào cho tra cứu đơn bằng Mã đơn + số điện thoại.
- [ ] Không còn MSW trong luồng đơn hàng khi chạy build production.
- [ ] Path của Endpoint mới thêm vào `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; hàm gọi API, mapper và schema response thuộc orders nằm trong `orders/_lib/`; schema dùng chung nhiều route ở `src/shared/api/schemas/`. Form schema và helper chỉ giao diện dùng nằm trong `_lib` của route hoặc `src/shared` ([ADR 0004](../../../../../canonical/adr/0004-backend-code-shared-or-module.md), [ADR 0005](../../../../../canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md)). Nhóm path cũ của luồng trong `ENDPOINTS` và handler MSW của nó bị xoá khi không còn caller. Xoá endpoint và zod schema cũ của luồng khi không còn caller; luồng cuối cùng bỏ axios xoá luôn `src/shared/api/legacy/http.ts`.

## Kiểm tra

- `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm build && pnpm check:no-msw`.
- Playwright project `real-backend` với Backend local, đơn tạo trước qua API của Backend (không cần 52): Khách hàng A xem lịch sử → mở chi tiết → huỷ đơn Chờ xác nhận; Khách hàng B mở đơn của A thấy trang không tìm thấy.
