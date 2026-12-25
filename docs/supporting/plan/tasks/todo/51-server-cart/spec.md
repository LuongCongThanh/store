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

# Spec 51: Giỏ hàng server và Add to Cart

Branch: `feature/51-server-cart`

Cross-repo blocked by: — (be-demo ticket 105 đã `done`; pin Contract Version từ `openapi-v0.18.0` trở lên, [86](../../done/86-api-contract-bump/spec.md) pin `openapi-v0.24.0`)

Work Item: `P2-CRT-SF` trong Phase 2 (workspace `docs/business-implementation/phases/phase-2.md`). Hành trình: J1 trong critical journeys (workspace `docs/testing/critical-journeys.md`).

## Problem Statement

Giỏ hàng đang là state phía client (localStorage `cart-storage-v2` và MSW), nút Add to Cart trên PDP đang tắt. ADR 0027 của be-demo (ticket 105) đổi nghiệp vụ: chỉ Khách hàng đã đăng nhập mới có Giỏ hàng (BR-CRT-01); giỏ vãng lai, header `X-Cart-Session` và Gộp giỏ (`/cart/merge`) đã bị bỏ. Từ `openapi-v0.18.0`, Backend chỉ còn `GET /api/v1/cart/me` và `POST`/`PATCH`/`DELETE /api/v1/cart/me/items[/{itemId}]`, đều cần Bearer; chưa đăng nhập nhận 401. Người chưa đăng nhập chỉ xem, tìm và lọc Sản phẩm.

Code hiện tại vẫn theo mô hình cũ: `mergeCartOnLogin` và `mergeCartAfterLogin` trong `cart/_lib/`, phần giỏ của `src/shared/hooks/useMergeGuestDataOnLogin.ts`, `ENDPOINTS.cart.merge`, và route `cart` nằm ngoài `(shop)/(protected)/`. `AuthGuard` chuyển sang trang đăng nhập không kèm `returnUrl`, khác proxy.

## Solution

Chuyển module `cart` sang `/api/v1/cart/me*` qua client của [54](../../done/54-api-client-foundation/spec.md). Người chưa đăng nhập không gọi API giỏ: Add to Cart và giỏ trên header dẫn sang trang đăng nhập với `returnUrl`. Route `cart` chuyển vào `(shop)/(protected)/cart/`; AGENTS.md, ADR 0003, `PROTECTED_PATTERNS` trong `src/proxy.ts` và comment của `(protected)/layout.tsx` đổi trong cùng thay đổi. `AuthGuard` chuyển hướng kèm `returnUrl` như proxy. Giỏ local cũ bị bỏ, không chuyển lên server. Storefront không tự tính tồn kho hay giá. Code mới gọi người chưa đăng nhập là `Visitor` (`GLOSSARY.md`), không dùng `Guest`.

Ngoài phạm vi: Wishlist (vẫn lưu local và gộp khi đăng nhập như hiện tại).

## Acceptance criteria

- [ ] Người chưa đăng nhập bấm Add to Cart thì sang `/<locale>/login?returnUrl=<đường dẫn PDP kèm query>`; đăng nhập xong quay lại PDP và giỏ không tự thêm. Khi chưa đăng nhập, Storefront không gọi endpoint giỏ nào.
- [ ] Icon giỏ trên header: chưa đăng nhập thì không có badge, mở drawer hiện lời nhắc "Đăng nhập để xem giỏ hàng" (vi/en) kèm nút đăng nhập với `returnUrl` là trang hiện tại. Đã đăng nhập thì badge là tổng số lượng theo `GET /cart/me`.
- [ ] Khách hàng thêm, sửa số lượng và xoá Biến thể qua `/cart/me/items`; giỏ giống nhau trên nhiều thiết bị và còn sau khi tải lại trang (BR-CRT-01).
- [ ] Route `/cart` nằm trong `(shop)/(protected)/`; vào `/cart` khi chưa đăng nhập thì sang trang đăng nhập với `returnUrl=/<locale>/cart`, cả qua proxy và qua `AuthGuard`. `AuthGuard` luôn kèm `returnUrl` của trang đang mở. AGENTS.md (danh sách route cần đăng nhập), [ADR 0003](../../../../../canonical/adr/0003-route-local-screen-code.md) (đường dẫn `_lib` của cart), `PROTECTED_PATTERNS` và test giữ hai danh sách khớp nhau được cập nhật cùng thay đổi.
- [ ] Giới hạn 10 mỗi Biến thể (BR-CRT-05): UI không cho chọn quá 10. Backend trả 409 thì tải lại giỏ và hiện một thông báo chung "số lượng đã được điều chỉnh theo tồn kho"; 404 thì hiện Biến thể không còn bán. Rẽ nhánh theo HTTP status và `ApiError`, không theo chuỗi message (Backend không trả `code` cho các lỗi này).
- [ ] Giá trong giỏ là Giá áp dụng hiện tại do Backend trả; dòng có `priceChanged` hiện thông báo giá đã đổi (BR-CRT-04).
- [ ] Add to Cart chỉ bật khi đã chọn đủ size và màu; Biến thể hết hàng không thêm được (BR-CAT-08). Cách hiển thị nhãn hết hàng theo quyết định "PDP availability UX" trong release gates của workspace.
- [ ] Giỏ local cũ bị bỏ: khoá `cart-storage-v2` bị xoá khỏi localStorage khi tải app và không được gửi lên server. `mergeCartOnLogin`, `mergeCartAfterLogin`, `ENDPOINTS.cart.merge`, handler MSW của merge và phần giỏ trong `useMergeGuestDataOnLogin` bị gỡ; phần Wishlist giữ nguyên.
- [ ] Phiên hết hạn khi đang ở giỏ (refresh thất bại) thì về trạng thái Người chưa đăng nhập và sang trang đăng nhập với `returnUrl`; giỏ trên server không mất.
- [ ] Không còn MSW trong luồng giỏ khi chạy build production.
- [ ] Path của Endpoint mới thêm vào `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; hàm gọi API và mapper mới nằm trong `_lib/api/` của route sở hữu domain, schema Cart dùng chung với Checkout trong `src/shared/api/schemas/`; form schema và helper chỉ giao diện dùng nằm trong `_lib` của route hoặc `src/shared` ([ADR 0004](../../../../../canonical/adr/0004-backend-code-shared-or-module.md), [ADR 0005](../../../../../canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md)). Nhóm path cũ của luồng trong `ENDPOINTS` và handler MSW của nó bị xoá khi không còn caller. Xoá endpoint và zod schema cũ của luồng khi không còn caller; luồng cuối cùng bỏ axios xoá luôn `src/shared/api/legacy/http.ts`.

## Kiểm tra

- `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm build && pnpm check:no-msw`.
- Playwright project `real-backend` với Backend local: Người chưa đăng nhập bấm Add to Cart → đăng nhập → quay lại PDP → thêm Biến thể → tải lại trang vẫn còn → sửa số lượng → xoá.
