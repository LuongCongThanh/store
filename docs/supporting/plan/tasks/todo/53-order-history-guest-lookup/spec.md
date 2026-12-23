---
status: todo
blocked-by: [52-cod-checkout-real-api]
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 53: Lịch sử đơn và tra cứu đơn Khách vãng lai

Branch: `feature/53-order-history-guest-lookup`

Cross-repo blocked by: — (be-demo#30 đã `done`; pin Contract Version từ `openapi-v0.19.0` trở lên, Storefront đang pin `openapi-v0.9.0`)

Work Item: `P2-ORD-SF` trong Phase 2 (workspace `docs/business-implementation/phases/phase-2.md`). Hành trình: J7 trong critical journeys (workspace `docs/testing/critical-journeys.md`).

## Problem Statement

Lịch sử đơn và tra cứu đơn đang chạy qua MSW. be-demo task 30 định nghĩa cách truy cập: Khách vãng lai xem đơn vừa đặt trong 30 phút, sau đó tra cứu bằng Mã đơn + số điện thoại để mở phiên 30 phút; Khách hàng xem lịch sử và chi tiết theo bản chụp lúc đặt.

## Solution

Sau khi be-demo task 30 merge và có Contract Version chứa nó, pin version đó, chạy `pnpm gen:api` và chuyển module `orders` sang endpoint thật. Trạng thái và hành động của đơn lấy từ Backend.

## Acceptance criteria

- [ ] Khách hàng xem danh sách đơn và chi tiết Dòng đơn theo bản chụp lúc đặt (BR-ORD-02); đổi catalog không đổi đơn đã mua.
- [ ] Khách vãng lai xem đơn vừa đặt không cần tra cứu trong cửa sổ Backend cho phép.
- [ ] Tra cứu bằng Mã đơn + số điện thoại; sai tổ hợp hiện một thông báo chung không cho biết trường nào sai; bị giới hạn tần suất thì hiện thông báo chờ.
- [ ] Người mua B mở đơn của A nhận 404, không lộ dữ liệu (J7).
- [ ] Hết phiên tra cứu thì yêu cầu tra cứu lại.
- [ ] Nhãn trạng thái đơn theo locale (dùng kết quả của [04](../../done/04-order-status-badge-i18n/spec.md) nếu đã có).
- [ ] Huỷ đơn chưa bật (chờ be-demo task 31 ở Phase 3).
- [ ] Không còn MSW trong luồng đơn hàng khi chạy build production.
- [ ] Path của Endpoint mới thêm vào `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; hàm gọi API, mapper và schema response thuộc orders nằm trong `orders/_lib/`; schema dùng chung nhiều route ở `src/shared/api/schemas/`. Form schema và helper chỉ giao diện dùng nằm trong `_lib` của route hoặc `src/shared` ([ADR 0004](../../../../../canonical/adr/0004-backend-code-shared-or-module.md), [ADR 0005](../../../../../canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md)). Nhóm path cũ của luồng trong `ENDPOINTS` và handler MSW của nó bị xoá khi không còn caller. Xoá endpoint và zod schema cũ của luồng khi không còn caller; luồng cuối cùng bỏ axios xoá luôn `src/shared/api/legacy/http.ts`.

## Kiểm tra

- `pnpm gen:api`, `pnpm typecheck`, `pnpm test`, `pnpm build`.
- Playwright với Backend local: đặt đơn vãng lai → tra cứu → xem chi tiết; Khách hàng xem lịch sử.
