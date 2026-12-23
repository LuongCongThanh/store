# Tích hợp API

Storefront sở hữu client, Backend sở hữu domain/transport, CMS sở hữu back-office. Đối chiếu source ngày 27/11/2026, đường dẫn client đối chiếu lại ngày 06/12/2026; client, generated contract và danh sách Endpoint ở `src/shared/api`; request functions cùng schema route-owned nằm trong `_lib/` của route sở hữu.

## Proxy và môi trường

| Nơi gọi             | Đường đi                                                                   |
| ------------------- | -------------------------------------------------------------------------- |
| Browser catalog     | `/api/v1/*` cùng origin → rewrite trong `next.config.ts` → `API_ORIGIN`    |
| Node catalog client | `API_BASE_URL` từ `NEXT_PUBLIC_SITE_URL`, mặc định `http://localhost:3000` |
| Public SSR reader   | Gọi thẳng `API_ORIGIN` + `/api/v1`                                         |

`API_ORIGIN` mặc định `http://localhost:8080`. Khai báo local theo `.env.example`, giữ origin nhất quán. `NEXT_PUBLIC_SITE_URL` là origin Storefront duy nhất. Schema `src/shared/config/env.ts` được `next.config.ts` gọi khi khởi động: thiếu `NEXT_PUBLIC_SITE_URL`, hoặc thiếu `API_ORIGIN` khi `NODE_ENV=production`, thì `next dev/build/start` dừng và nêu tên biến. Code app không gọi `parseEnv`; nó import các hàm đọc lúc chạy cùng file (`API_BASE_URL`, `readServerApiOrigin`, và `readSiteOrigin` cho origin Storefront không có `/` cuối trong URL tuyệt đối như JSON-LD). Same-origin proxy không chứng minh cookie auth thật đã hoạt động; không đặt secret trong biến `NEXT_PUBLIC_*`.

`next.config.ts` đặt header bảo mật cho mọi route (`X-Content-Type-Options`, `Referrer-Policy`, `X-Frame-Options: DENY`, `Permissions-Policy`; thêm HSTS khi `NODE_ENV=production`) và giới hạn host ảnh của `/_next/image` (`src/shared/config/next-policy.ts`): `i.pravatar.cc`, `placehold.co`, `localhost` chỉ ngoài production, và host storage của Backend nếu đặt `IMAGE_STORAGE_HOST` (hostname trần, ví dụ `bucket.s3.amazonaws.com`). Không đặt biến này thì không có host storage nào được phép. Content-Security-Policy chưa có (task riêng).

## Contract pin và mapper

`scripts/gen-api.mjs` pin file `openapi.json` của một release `openapi-v<version>` của `be-demo` (Contract Version mới nhất lúc bắt đầu Ticket); số phiên bản chỉ ghi trong script này. `pnpm gen:api` sinh `src/shared/api/generated/openapi.ts`; `OPENAPI_URL` cho phép thử URL/local path khác. Không sửa generated file bằng tay. CI regenerate và kiểm diff.

Endpoint catalog dùng generated schemas qua `openapi-fetch` (path, query, body, response có kiểu theo `paths`); path lấy từ `ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`; mapper thuần ở `products/_lib/api/catalog.mapper.ts`, model nằm cùng `CatalogApi` trong `products/_lib/api/catalog.api.ts`. Một cài đặt `createCatalogApi(client)` dùng cho cả browser (`products/_lib/api/catalog.ts`) và server (`products/_lib/server/catalog.ts`). Component dùng model, không đoán DTO từ contract mới hơn. Pin catalog không chứng minh checkout/auth đã cutover.

`contract-bump.yml` và `scripts/contract-bump.sh` dùng `CONTRACT_BUMP_TOKEN` (Contents + Pull requests read/write), thiếu token thì bỏ qua. Workflow mở PR vào `dev`: patch tự squash merge khi CI xanh; minor được xử lý là breaking change và chờ sửa caller. Chỉ giữ một PR bump mở.

Generated contract luôn ở `src/shared/api/generated/`. Schema Zod dùng chung nhiều route hoặc cần bởi shared client nằm trong `src/shared/api/schemas/`; schema chỉ phục vụ endpoint của một route nằm cạnh endpoint trong `_lib/schemas/` của route đó. Form schema vẫn tách riêng khỏi transport schema. Type `Product`/`Sku` của mock API (wishlist, cart, MSW fixtures) không phải schema nên nằm cùng transport cũ ở `src/shared/api/legacy/mock-product.ts` và bị xoá cùng `legacy/` ở ticket 50–53.

Khi bump: xác minh release → cập nhật pin → gen:api → typecheck/focused tests → sửa caller → lint/build. Thay đổi UI/domain cần quyết định trước; quy tắc Git theo [CONTRIBUTING](../../../CONTRIBUTING.md).

## Client `/api/v1`

`src/shared/api/backend-client.ts` tạo client chỉ lo transport: base URL, header auth, một lần refresh khi 401, timeout và map lỗi. Session nằm sau `SessionStore` (`src/shared/api/session-store.ts`) được inject; access token chỉ ở memory, không vào Web Storage hay URL.

|                    | Browser (`src/shared/api/browser-client.ts`)                  | Server (`src/shared/api/server-backend-client.ts`)                                                                                           |
| ------------------ | ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Instance           | Một instance lazy cho mỗi tab (`client-only`)                 | Instance mới mỗi lần gọi `createServerBackendClient()` (`server-only`)                                                                       |
| Base URL           | Origin của trang, qua rewrite `/api/v1`                       | `API_ORIGIN` (`readServerApiOrigin()`)                                                                                                       |
| Session            | `getBrowserSessionStore()`                                    | `anonymousSession`, hoặc `SessionStore` theo request do caller truyền                                                                        |
| Refresh khi 401    | Có, một promise dùng chung cho mỗi instance                   | Không bao giờ                                                                                                                                |
| Cache, credentials | `same-origin`; timeout `BROWSER_REQUEST_TIMEOUT_MS` = 10 giây | `no-store`, `omit`; timeout `SERVER_REQUEST_TIMEOUT_MS` = 5 giây, không retry; lỗi điều khiển của Next (`unstable_rethrow`) đi tới framework |

Refresh theo Backend: `POST /api/v1/auth/login` trả `accessToken`; refresh token chỉ ở cookie `refresh_token` (`HttpOnly; Secure; SameSite=Strict; Path=/api/v1/auth`). Gặp 401 ngoài `/api/v1/auth/*`, client gọi `POST /api/v1/auth/refresh` không body với `credentials: 'same-origin'` (browser tự gửi cookie), rồi thử lại request một lần. Nhiều 401 cùng lúc chỉ tạo một refresh. Refresh trả 401 thì xoá session và gọi `onSessionExpired`; refresh 429, 5xx hay lỗi mạng thì giữ session và ném lỗi đó. Vì cookie có `Path=/api/v1/auth`, request trang (SSR) không mang refresh token: server không có session của người dùng trừ khi được truyền vào.

`src/shared/api/legacy/http.ts` (transport axios, gồm cả auth runtime) còn phục vụ auth (gồm `AuthRuntimeProvider`), account (profile, address), cart, wishlist, checkout, orders cho tới khi các flow đó cutover (task 50–53).

### Map lỗi

`unwrap(result)` trả `data`, hoặc ném `ApiError` có `status`, `code`, `messages` và `requestId`.

| Tình huống                                                       | `code`                                                                                                                       |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `ErrorResponseDto` 400 / 401 / 403 / 404 / 409 / 422 / 429 / 503 | `VALIDATION` / `UNAUTHENTICATED` / `FORBIDDEN` / `NOT_FOUND` / `CONFLICT` / `UNPROCESSABLE` / `RATE_LIMITED` / `UNAVAILABLE` |
| `ErrorResponseDto` 5xx khác                                      | `SERVER_ERROR`                                                                                                               |
| `message` là mảng                                                | Mọi phần tử vào `messages`; `message` là phần tử đầu                                                                         |
| Envelope MSW cũ `{ error: { code, message } }`                   | Giữ code của envelope (tới khi 50–53 xoá handler)                                                                            |
| Body không khớp shape nào                                        | `UNKNOWN_ERROR`                                                                                                              |
| Không có response: mạng / timeout / hủy (status 0)               | `NETWORK_ERROR` / `REQUEST_TIMEOUT` / `REQUEST_CANCELED`                                                                     |
| Body 2xx không phải JSON                                         | `INVALID_RESPONSE`                                                                                                           |

Request-scoped prefetch, hydration và danh sách route hiện có nằm trong [kiến trúc SSR](README.md#ssr-public-catalog).

## MSW boundary

Mock chỉ bật khi `NEXT_PUBLIC_API_MOCKING` đúng chuỗi `true`. Server khởi động qua instrumentation; browser adapter trong `src/testing/msw/adapters/browser.ts` cung cấp readiness gate được auth/cart/wishlist chờ trước request. Handler chuyển tiếp auth/profile/address/cart/wishlist/checkout/orders; catalog `/api/v1` vẫn gọi API thật, unhandled request bypass.

MSW chỉ có ở development và test (ticket 55):

- `adapters/browser.ts` và `adapters/server.ts` `import()` module MSW trong `if (process.env.NEXT_PUBLIC_API_MOCKING === 'true')` viết literal ngay tại `if`, để webpack bỏ cả chunk khi build với flag `false`. Đọc flag qua biến của module khác thì chunk vẫn còn.
- `src/shared/config/env.ts` dừng `next build`/`next start` khi `NODE_ENV=production` mà `NEXT_PUBLIC_API_MOCKING=true`.
- `public/mockServiceWorker.js` không nằm trong git: `predev` sinh bằng `msw init public --save=false`, `prebuild` xoá. Vitest dùng `msw/node`, không cần file này.
- ESLint cấm `msw`, `msw/*`, `@/testing/msw/mocks/*`, `@/testing/msw/*` trong `src/**`, trừ chính hai thư mục đó, hai adapter, `src/testing/**` và file test.
- `pnpm check:no-msw` (`scripts/check-no-msw.ts`) quét `.next/static`, `.next/server` sau build và fail khi gặp dấu vết MSW hoặc còn worker trong `public/`; CI chạy ngay sau `pnpm run build`. `e2e/production/mock-boundary.spec.ts` kiểm `/mockServiceWorker.js` trả 404.

Fixture/persistence phục vụ dev/test. Token mock ở memory, reload mất session. Tắt flag không tự làm endpoint, DTO hoặc session tương thích API thật; giữ handler đến khi flow tương ứng cutover và có regression checks.

## Trước khi cutover một flow

1. Xác minh endpoint và contract đã phát hành; đối chiếu request/response/error, session và ownership.
2. Map DTO tại integration; kiểm loading/empty/error/retry, query invalidation và `vi`/`en`.
3. Chạy focused integration và hành trình browser với API thật; chỉ gỡ mock của flow đã có bằng chứng.
4. Giữ giá/stock/quote/idempotency/payment/return do API quyết định; xem [điều kiện giữ khi cutover](#điều-kiện-giữ-khi-cutover). Thứ tự các ticket cutover ở [plan](../../supporting/plan/README.md#thứ-tự-thực-hiện).

Nguồn nghiệp vụ thuộc `be-demo/GLOSSARY.md`, ADR và OpenAPI của Backend; thuật ngữ kỹ thuật CMS thuộc repo `cms`. Hai consumer không gọi nhau; sibling repo không bắt buộc có trong checkout frontend.

## Điều kiện giữ khi cutover

- Product → Variant → SKU; giá, discount, stock, filter/sort và các hành động Order theo API. Backend là nguồn sự thật; không dùng localStorage hay catalog mới để viết lại OrderLine snapshot.
- Chỉ Khách hàng đã đăng nhập có Giỏ hàng (ADR 0027 của be-demo): giỏ ở server, đồng nhất đa thiết bị; không có giỏ vãng lai hay gộp giỏ. Người chưa đăng nhập chỉ xem, tìm và lọc Sản phẩm. Quote xác nhận subtotal, Voucher, shipping và tổng; thay đổi giá/stock phải lấy quote mới với feedback rõ.
- Retry/double-click đặt đơn dùng idempotency key cho cùng lần đặt. API quản lý reservation/expiry, concurrency tồn kho và Order transition.
- Payment return phục vụ UX; API IPN xác thực và quyết định paid. Shipping/email/side effects do API/worker xử lý. Storefront không tự quyết refund hoặc inventory.
- Customer tách khỏi role nội bộ; API enforce authorization/ownership. Consent, retention và access/erasure cần contract trước go-live.
- Một Store/một Warehouse; không tenant header và không gọi CMS từ Storefront. Wishlist ngoài MVP API có thể tiếp tục local trong boundary riêng.

Readiness cần đi qua API thật: publish/stock → catalog; đăng nhập → giỏ → quote → đặt/thanh toán → lịch sử đơn; return/refund và consent khi nằm trong phạm vi release. Kiểm endpoint, integration và browser journey trước khi gỡ mock.

Chi tiết nghiệp vụ lịch sử được giữ tại [commerce context](../../supporting/plan/tasks/done/07-workflow-structure-map/commerce-context.md), cần xác minh lại với Backend trước khi áp dụng.
