---
status: todo
blocked-by: [51-server-cart]
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 52: Tính thử và đặt đơn COD qua API thật

Branch: `feature/52-cod-checkout-real-api`

Cross-repo blocked by: be-demo `GET /api/v1/provinces` và `GET /api/v1/provinces/{code}/wards` (có trong `docs/canonical/architecture/modules/fulfillment.md` của be-demo nhưng chưa có trong Contract Version nào và chưa có ticket). Pin Contract Version từ `openapi-v0.18.0` trở lên và có hai endpoint trên.

Work Item: `P2-CHK-SF` trong Phase 2 (workspace `docs/business-implementation/phases/phase-2.md`). Hành trình: J1, J2, J3 trong critical journeys (workspace `docs/testing/critical-journeys.md`).

## Problem Statement

Checkout đang chạy qua MSW, form địa chỉ còn 3 cấp (có quận/huyện). Backend đã có `POST /api/v1/checkout/quote` và `POST /api/v1/checkout/orders/COD` (be-demo task 28); từ `openapi-v0.18.0` cả hai cần Bearer (ADR 0027 của be-demo): chỉ Khách hàng đã đăng nhập mới đặt đơn. Quote nhận `items`, `contactName`, `contactPhone`, `contactEmail?`, `shippingAddress`, `shippingProvinceCode`, `shippingWardCode` và `voucherCode?`; không có trường đồng ý dữ liệu hay hoá đơn (đồng ý chỉ hỏi lúc đăng ký, CMP-01). Đặt đơn COD nhận `{ quoteId }` và header `Idempotency-Key` bắt buộc; Backend tính lại tổng và chỉ tạo đơn khi khớp Tính thử Người mua đã xác nhận (BR-ORD-07).

Lỗi quote và đặt đơn không có `code`: quote trả 400/404 khi Biến thể thiếu hàng hoặc không còn bán; đặt đơn trả 409 cho nhiều nguyên nhân (quote hết hạn; giá, tồn kho, Voucher hoặc phí ship đổi; tổng bằng 0; vượt hạn mức COD; `Idempotency-Key` dùng lại với body khác). Storefront chỉ phân biệt được theo HTTP status.

## Solution

Chuyển module `checkout` sang endpoint thật qua client của [54](../../done/54-api-client-foundation/spec.md): form địa chỉ 2 cấp chọn tỉnh/thành và phường/xã từ Backend, thông tin liên hệ điền sẵn từ `GET /api/v1/me`, Voucher gửi trong quote. Nút đặt đơn gửi một `Idempotency-Key` cố định cho một lần đặt với một quote. Mọi con số hiển thị lấy từ quote của Backend. Lỗi rẽ nhánh theo HTTP status, không theo chuỗi message.

Ngoài phạm vi: chọn địa chỉ đã lưu (`/api/v1/me/addresses`, để ticket sổ địa chỉ); thanh toán online (Phase 3).

## Acceptance criteria

- [ ] Địa chỉ giao hàng 2 cấp: chọn tỉnh/thành rồi phường/xã từ `GET /provinces` và `GET /provinces/{code}/wards`, kèm địa chỉ chi tiết (BR-ORD-04). Form không còn trường quận/huyện.
- [ ] Họ tên, số điện thoại và email liên hệ điền sẵn từ hồ sơ `GET /me`, Người mua sửa được trước khi tính thử.
- [ ] Hiển thị Tạm tính, giảm giá Voucher, phí ship và Tổng tiền đơn đúng quote (BR-ORD-01, BR-PRC-07); không tự tính lại ở client.
- [ ] Áp và gỡ Voucher bằng cách tính thử lại; quote bị từ chối vì Voucher thì hiện một thông báo chung theo locale (BR-VCH-01–10, J3).
- [ ] Bấm đặt đơn hai lần hoặc thử lại sau lỗi mạng chỉ tạo đúng một đơn: cùng quote thì dùng lại cùng `Idempotency-Key`; quote mới thì dùng key mới (J1).
- [ ] Đặt đơn nhận 409 hoặc 404 (quote không còn): không tạo đơn, tự tính thử lại và hiện quote mới kèm thông báo chung "giá, tồn kho hoặc phí ship đã thay đổi, vui lòng kiểm tra lại"; Người mua đặt lại thành công (BR-ORD-07, BR-INV-06, J2). Tính thử lại bị 400/404 thì hiện thông báo chung có Biến thể không đủ hàng và dẫn về giỏ.
- [ ] `429` hiện thông báo thử lại sau; `401` đi theo luồng phiên hết hạn của 50 (sang trang đăng nhập với `returnUrl=/<locale>/checkout`, giỏ trên server không mất).
- [ ] Checkout không có checkbox đồng ý xử lý dữ liệu và không có thông tin hoá đơn.
- [ ] Đặt đơn thành công hiện Mã đơn và link tới `/<locale>/orders/<Mã đơn>`; giỏ hiển thị theo `GET /cart/me` sau khi đặt.
- [ ] Không còn MSW trong luồng checkout COD khi chạy build production. Thanh toán online vẫn ẩn tới Phase 3.
- [ ] Path của Endpoint mới thêm vào `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; hàm gọi API và mapper nằm trong `_lib/api/` của route sở hữu domain; schema response nằm trong `_lib/schemas/` của owner, schema dùng chung ở `src/shared/api/schemas/`; form schema và helper chỉ giao diện dùng nằm trong `_lib` của route hoặc `src/shared` ([ADR 0004](../../../../../canonical/adr/0004-backend-code-shared-or-module.md), [ADR 0005](../../../../../canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md)). Nhóm path cũ của luồng trong `ENDPOINTS` và handler MSW của nó bị xoá khi không còn caller. Xoá endpoint và zod schema cũ của luồng khi không còn caller; luồng cuối cùng bỏ axios xoá luôn `src/shared/api/legacy/http.ts`.

## Theo dõi

Đề xuất cho be-demo (không chặn ticket này): thêm `code` vào `ErrorResponseDto` cho lỗi giỏ 409 (hết hàng, chạm giới hạn số lượng), quote 400/404 (Biến thể thiếu hàng hoặc không còn bán, kèm số còn lại) và từng loại 409 khi đặt COD (quote hết hạn, giá/tồn kho đổi, tổng bằng 0, vượt hạn mức COD, `Idempotency-Key` xung đột). Khi có `code`, Storefront có thể hiện Biến thể thiếu kèm số còn lại và thông báo riêng cho tổng bằng 0 (BR-ORD-09) hay vượt hạn mức COD.

## Kiểm tra

- `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm build && pnpm check:no-msw`.
- Playwright project `real-backend` với Backend local: Khách hàng đăng nhập → giỏ → chọn địa chỉ 2 cấp → quote → áp Voucher → đặt COD bấm hai lần → một đơn → mở trang đơn từ màn thành công.
