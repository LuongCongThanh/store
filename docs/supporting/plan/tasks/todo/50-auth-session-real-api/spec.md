---
status: todo
blocked-by: [54-api-client-foundation, 55-mock-boundary-real-backend-e2e]
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 50: Auth và session qua API thật

Branch: `feature/50-auth-session-real-api`

Cross-repo blocked by: be-demo Ticket 98 (`98-google-login-links-pending-account`), 99 (`99-client-surface-header`), 100 (`100-me-for-every-account`) và Contract Version chứa cả ba.

Work Item: `P2-IDN-SF` trong Phase 2 (workspace `docs/business-implementation/phases/phase-2.md`).

## Problem Statement

Đăng ký, đăng nhập, xác thực email, quên mật khẩu, hồ sơ và đăng xuất trên Storefront đang chạy qua MSW với path cũ (`/api/auth/*/`, `/api/auth/me/`) và axios `src/shared/api/legacy/http.ts`. Backend đổi luồng định danh theo ADR 0022 của be-demo (viết lại ngày 2026-12-07): đăng nhập phải khai `X-Client-Surface: storefront` và Backend tự từ chối Tài khoản nội bộ bằng lỗi chung; `GET /auth/me` bị gỡ, hồ sơ ở `GET`/`PATCH /me`; đăng nhập Google lần đầu phải có đồng ý dữ liệu; không còn khoá đăng nhập. Đăng ký bằng Link kích hoạt, đặt mật khẩu và quên mật khẩu tách sang [81](../81-register-activation-link/spec.md); đổi mật khẩu sang [82](../82-change-password/spec.md). Giỏ hàng gộp khi đăng nhập ([51](../51-server-cart/spec.md)) và lịch sử đơn ([53](../53-order-history-guest-lookup/spec.md)) đều cần session thật.

Phần nền đã thuộc ticket khác: [54](../../done/54-api-client-foundation/spec.md) pin Contract Version mới nhất và tạo client `/api/v1` (Bearer, một lần refresh khi 401, session store inject, client SSR theo request, map `ErrorResponseDto` thành `ApiError`). [55](../../done/55-mock-boundary-real-backend-e2e/spec.md) cấm MSW trong build production và thêm project Playwright `real-backend`. Ticket này chỉ làm màn hình và flow.

## Solution

Chuyển phiên đăng nhập và hồ sơ sang endpoint thật qua client của 54: đăng nhập email và Google, refresh, đăng xuất, đăng xuất mọi thiết bị, `GET`/`PATCH /me`. Hàm gọi API mới đặt trong `(auth)/_lib/api/auth.ts` và `account/_lib/api/profile.ts` (ADR 0005), theo mẫu `createCatalogApi(client)` ở `products/_lib/api/catalog.api.ts`. Auth store (`src/modules/auth/stores/auth.store.ts`) cài `SessionStore` cho `getBrowserBackendClient()`, nối `onSessionExpired` về trạng thái Khách vãng lai, và bỏ `refreshToken` khỏi store (refresh token chỉ nằm trong cookie HttpOnly của Backend). Gỡ endpoint auth/profile cũ khỏi `legacy/http.ts`; giữ handler MSW tương ứng cho test cho tới khi không còn test nào dùng. Backend là nguồn sự thật cho session và quyền; Storefront không tự suy role.

## Acceptance criteria

- [ ] Client của 54 gắn `X-Client-Surface: storefront` vào **mọi** request.
- [ ] Đăng nhập, đăng xuất và đăng xuất mọi thiết bị dùng endpoint `/api/v1/auth/*` qua client của 54 (US-502, US-508).
- [ ] Tải lại trang khi refresh cookie còn hạn thì khôi phục session (gọi refresh lúc khởi động). Refresh thất bại thì về trạng thái Khách vãng lai, không vòng lặp.
- [ ] Không lưu access token hay refresh token trong `localStorage`, `sessionStorage` hoặc URL; store không còn field `refreshToken`.
- [ ] SSR không rò session giữa các request. Refresh cookie có `Path=/api/v1/auth`, nên request trang không mang session: trang cần đăng nhập (`/account`, `/checkout`) lấy dữ liệu người dùng ở client. Nếu cần SSR có session, dừng và ghi đề xuất cho Backend thay vì tự đổi cookie.
- [ ] Trang tài khoản đọc và sửa hồ sơ qua `GET/PATCH /api/v1/me`: họ tên, số điện thoại, ngôn ngữ giao diện và ngôn ngữ email; email chỉ đọc (US-505, US-506). Storefront không tự lọc theo loại Tài khoản: Backend từ chối Tài khoản nội bộ ngay lúc đăng nhập.
- [ ] Google login (`POST /api/v1/auth/google`) có nút và luồng. Backend trả `consent_required` (email chưa có Tài khoản) thì hiện checkbox đồng ý xử lý dữ liệu, không tick sẵn, có link chính sách bảo mật, rồi gọi lại với `consent: true` (US-502 AC2, CMP-01). Chưa có client ID cho môi trường thì ẩn nút và ghi vào report.
- [ ] Lỗi từ Backend hiện thông báo theo locale vi/en, dựa trên `ApiError.code`/status, không dựa vào chuỗi message. Mọi lỗi đăng nhập `401` (sai mật khẩu, Tài khoản Chờ kích hoạt, Vô hiệu hoá, Tài khoản nội bộ) hiện **một** thông báo "Email hoặc mật khẩu không đúng" (BR-AUTH-01); `429` hiện thông báo thử lại sau. Không còn thông báo "email chưa xác thực" hay "bị khoá".
- [ ] Không còn endpoint auth/profile nào gọi path cũ; `grep -rn "/api/auth/" src --include=*.ts --include=*.tsx` chỉ còn trong `mocks/` và test.
- [ ] Path của Endpoint mới thêm vào `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; hàm gọi API, mapper và schema response chỉ dùng bởi auth nằm trong `(auth)/_lib/`; schema dùng chung nhiều route ở `src/shared/api/schemas/`. Form schema và helper chỉ giao diện dùng nằm trong `_lib` của route hoặc `src/shared` ([ADR 0004](../../../../../canonical/adr/0004-backend-code-shared-or-module.md), [ADR 0005](../../../../../canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md)). Nhóm path cũ của luồng trong `ENDPOINTS` và handler MSW của nó bị xoá khi không còn caller. Xoá endpoint và zod schema cũ của luồng khi không còn caller; luồng cuối cùng bỏ axios xoá luôn `src/shared/api/legacy/http.ts`.
- [ ] Code gọi người mua đã đăng nhập là Khách hàng (`Customer`, `GLOSSARY.md`): đổi `AuthUser` (từ `(auth)/_lib/api/auth.ts`, thay alias `User` đã bỏ) thành `Customer` ở code session và profile.

## Kiểm tra

- `pnpm typecheck`, `pnpm test`, `pnpm build && pnpm check:no-msw`.
- Playwright project `real-backend` (55) với Backend local: đăng nhập bằng Khách hàng có sẵn → tải lại trang vẫn đăng nhập → sửa hồ sơ → đăng xuất; đăng nhập bằng Tài khoản nội bộ nhận lỗi chung. Luồng đăng ký kiểm ở 81.
