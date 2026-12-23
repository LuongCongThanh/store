---
status: done
blocked-by: []
pr: 186
kind: refactor
approved:
  files:
    - package.json
    - pnpm-lock.yaml
    - scripts/gen-api.mjs
    - src/integrations/backend/generated/openapi.ts
    - vitest.config.ts
    - scripts/check-module-boundaries.ts
  commands:
    - pnpm gen:api
    - pnpm add --save-exact openapi-fetch@*
    - pnpm install --frozen-lockfile
retro-turns:
allow-test-changes: true
---

# Spec 54: Nền client `/api/v1` cho browser và server

Branch: `chore/54-api-client-foundation`

Cross-repo blocked by: —

Work Item: `P0-FND-SF-API` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`). Mở khoá Feature F06, F08, F09, F11 (workspace `docs/business-implementation/features.md`).

## Problem Statement

Storefront có hai đường HTTP và không đường nào đủ cho các flow cần đăng nhập:

- `client/fetcher.ts` (axios) giữ state ở cấp module: `inFlightRefresh` và adapter trong `client/runtime.ts`. Trên server, mọi request dùng chung state này, nên không có session theo request. Các endpoint gọi qua nó (auth, profile, address, cart, wishlist, checkout, orders) dùng path cũ `/api/auth/*/`, `/api/orders/`, `/api/cart/merge`, chỉ MSW trả lời.
- `server/http.ts` chỉ phục vụ đọc catalog ẩn danh. Browser catalog (`endpoints/catalog.ts`) lại đi qua axios, với `API_BASE_URL` khi chạy trên Node. Hai bản cùng gọi một path và cùng mapper.
- `ApiError.fromPayload` chỉ hiểu envelope MSW `{ error: { code, message } }`. Backend trả `ErrorResponseDto` `{ statusCode, message: string | string[], requestId }`, nên mọi lỗi thật thành `UNKNOWN_ERROR`.
- `scripts/gen-api.mjs` pin `openapi-v0.7.0`. Backend đã phát hành `openapi-v0.7.1` (release asset `openapi.json`, 2026-11-30) với auth, `/me`, địa chỉ, cart và COD, rồi `openapi-v0.8.0` (2026-12-01) không thêm hay bỏ operation nào. Quyết định 2026-12-01 (workspace, map `phase-0-decisions`, ticket 01): pin thẳng Contract Version mới nhất lúc bắt đầu Ticket (kiểm bằng `gh release list --repo LuongCongThanh/be-demo`), không ghi cứng một số.

Session theo Backend (`be-demo` tag `openapi-v0.7.1`, `src/modules/identity/auth/presentation/refresh-token-cookie.ts`):

- `POST /api/v1/auth/login` trả `LoginResponseDto { accessToken, user }`. Refresh token chỉ nằm trong cookie `refresh_token`: `HttpOnly; Secure; SameSite=Strict; Path=/api/v1/auth`, TTL mặc định 7 ngày.
- `POST /api/v1/auth/refresh` không có body, đọc cookie, xoay cookie và trả `RefreshResponseDto { accessToken }`; 401 khi cookie thiếu, hết hạn hoặc bị dùng lại; 429 khi vượt rate limit.
- Request cần đăng nhập gửi `Authorization: Bearer <accessToken>`. Access token mặc định 15 phút.

Cookie đi qua rewrite `/api/v1/*` của `next.config.ts`, nên là cookie first-party của origin Storefront. Vì `Path=/api/v1/auth`, request trang (SSR) không mang cookie này; server không có session của người dùng trừ khi được truyền vào.

## Solution

Một client `/api/v1` dùng chung cho browser và server, chỉ lo transport: base URL, header auth, một lần refresh khi 401, timeout và map lỗi. Session nằm sau interface được inject. Endpoint nhận client qua tham số, không tự chọn môi trường. Catalog chuyển sang client này. Không chuyển màn hình auth, cart, checkout, orders (thuộc [50](../../todo/50-auth-session-real-api/spec.md)–[53](../../todo/53-order-history-cancel/spec.md)); `fetcher.ts` và `runtime.ts` giữ nguyên cho các flow đó tới khi chúng cutover. Không đổi hành vi nhìn thấy được.

### 1. Pin contract

- `scripts/gen-api.mjs`: `PINNED` trỏ `.../releases/download/<Contract Version mới nhất>/openapi.json`; chạy `pnpm gen:api`.
- Contract mới thêm field bắt buộc `nameVi`, `nameEn`, `thumbnailUrl`, `bannerUrl` vào `CategoryTreeNodeDto`. Mapper catalog không đọc field mới (hiển thị tên tiếng Anh là ticket khác); chỉ sửa fixture có kiểu `CategoryTreeNodeDto` (`catalog.mapper.test.ts`, `e2e/support/catalog-fixtures.ts` và nơi `typecheck` báo).
- `docs/canonical/architecture/api-integration.md` ghi pin mới (dòng `be-demo/<Contract Version mới nhất>/openapi.json`, khớp `scripts/contract-bump.sh`).

### 2. Typed path bằng `openapi-fetch`

Thêm `openapi-fetch` (cùng tác giả `openapi-typescript` đang dùng), pin chính xác theo quy ước ticket 29, chọn bản ổn định mới nhất đã phát hành ít nhất hai tuần và tương thích `openapi-typescript@7.13.0`. Path, query, body và response được kiểm theo `paths` sinh ra; endpoint không viết tay path hay ép kiểu response. Không thêm thư viện HTTP khác; không dùng axios trong client mới.

### 3. Module và public API

Trong `src/integrations/backend/`:

| File                       | Trách nhiệm                                                                                                                    |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `client/session-store.ts`  | Interface `SessionStore`, `createMemorySessionStore()`, `anonymousSession` (luôn `null`, bỏ qua `set`)                         |
| `client/backend-client.ts` | `createBackendClient(options)`: fetch có auth, refresh dùng chung, timeout, map lỗi; `unwrap(result)`                          |
| `client/api-error.ts`      | Thêm `requestId`, `messages`, `ApiErrorCode`; parse cả `ErrorResponseDto` của Backend lẫn envelope MSW cũ                      |
| `client/browser-client.ts` | `import 'client-only'`; `getBrowserBackendClient()` và `getBrowserSessionStore()`: một instance lazy cho tab, refresh bật      |
| `server/backend-client.ts` | `import 'server-only'`; `createServerBackendClient(options?)`: instance mới mỗi lần gọi, thay `server/http.ts` (xoá file cũ)   |
| `endpoints/catalog.api.ts` | `createCatalogApi(client)`: một bản cài đặt 5 hàm catalog + mapper, không import runtime nào                                   |
| `endpoints/catalog.ts`     | Giữ tên export cho module (`getProducts`, `getProductBySlug`, `getCategoryTree`, `getSizes`, `getColors`), bind client browser |
| `server/catalog.ts`        | Giữ tên export (`getProductsServer`, …), mỗi lần gọi bind `createServerBackendClient()`                                        |

```ts
// client/session-store.ts
export interface SessionStore {
  getAccessToken(): string | null;
  setAccessToken(token: string | null): void;
}

// client/backend-client.ts
import type { Client } from 'openapi-fetch';
import type { paths } from '@/integrations/backend/generated/openapi';

export type BackendClient = Client<paths>;

export interface BackendClientOptions {
  /** '' trong browser (cùng origin, qua rewrite); `readServerApiOrigin()` trên server. */
  baseUrl: string;
  session: SessionStore;
  /** true: 401 thì gọi POST /api/v1/auth/refresh một lần rồi thử lại. Server luôn false. */
  refresh: boolean;
  /** Mặc định 'same-origin' (browser), server truyền 'omit'. */
  credentials?: RequestCredentials;
  cache?: RequestCache;
  timeoutMs?: number;
  /** Gọi khi refresh trả 401: session đã bị xoá. #50 nối vào auth store. */
  onSessionExpired?: () => void;
  /** Inject cho test; mặc định globalThis.fetch. */
  fetch?: typeof fetch;
}

export function createBackendClient(options: BackendClientOptions): BackendClient;

/** Trả `data`, hoặc ném `ApiError` đã map từ `error` + `response.status`. */
export function unwrap<T>(result: { data?: T; error?: unknown; response: Response }): T;

// endpoints/catalog.api.ts
export function createCatalogApi(client: BackendClient): {
  getProducts(query?: ProductQuery): Promise<ProductPage>;
  getProductBySlug(slug: string): Promise<ProductDetail>;
  getCategoryTree(): Promise<CategoryNode[]>;
  getSizes(): Promise<SizeOption[]>;
  getColors(): Promise<ColorOption[]>;
};
```

Nếu `openapi-fetch` làm một chữ ký trên không gõ được, giữ trách nhiệm và tên, ghi khác biệt vào `report.md`.

### 4. Hành vi transport

- Có access token thì gắn `Authorization: Bearer`. Không có thì không gửi header.
- Gặp 401 khi `refresh: true` và path không thuộc `/api/v1/auth/`: chờ một promise refresh dùng chung của **instance đó**. Nhiều request 401 cùng lúc chỉ tạo một `POST /api/v1/auth/refresh`. Refresh xong thì thử lại mỗi request một lần với token mới (clone request trước lần gửi đầu để gửi lại được body). Lần thử lại vẫn 401 thì ném `UNAUTHENTICATED`, không refresh tiếp.
- Refresh trả 401: `session.setAccessToken(null)`, gọi `onSessionExpired`, ném lỗi 401 của request gốc. Refresh lỗi 429, 5xx hoặc mạng: không xoá session, ném lỗi đó.
- Refresh gửi không body, `credentials: 'same-origin'`, để browser tự gửi cookie `refresh_token`. Storefront không đọc, không ghi, không lưu refresh token. Access token chỉ ở memory, không vào `localStorage`, `sessionStorage` hay URL.
- Server: `credentials: 'omit'`, `cache: 'no-store'`, timeout `SERVER_REQUEST_TIMEOUT_MS = 5_000` (giữ export cùng tên), không retry, không refresh, mặc định `anonymousSession`. Lỗi điều khiển của Next (`unstable_rethrow`) phải đi tới framework như `server/http.ts` đang làm. Không biến module-level nào giữ session hay promise refresh; caller muốn có session thì tự truyền `SessionStore` theo request.
- Browser: một instance lazy cho mỗi tab. Gọi `getBrowserBackendClient()` trên server thì ném lỗi rõ ràng.

### 5. Map lỗi

`ApiError` giữ constructor và các getter hiện có (`isUnauthorized`, `isNotFound`, …), thêm `requestId?: string` và `messages: string[]`.

- Body khớp `components['schemas']['ErrorResponseDto']`: `code` lấy theo status: 400 `VALIDATION`, 401 `UNAUTHENTICATED`, 403 `FORBIDDEN`, 404 `NOT_FOUND`, 409 `CONFLICT`, 422 `UNPROCESSABLE`, 429 `RATE_LIMITED`, 503 `UNAVAILABLE`, 5xx khác `SERVER_ERROR`. `message` là mảng thì nối vào `messages`, `message` của Error là phần tử đầu.
- Envelope MSW cũ giữ code của nó cho tới khi 50–53 xoá handler. Body không khớp shape nào: `UNKNOWN_ERROR` như hiện tại.
- Không có response: `NETWORK_ERROR`, `REQUEST_TIMEOUT`, `REQUEST_CANCELED` (status 0). JSON hỏng: `INVALID_RESPONSE`.
- Export `type ApiErrorCode` là union các code trên. Có test bảng cho từng status.

## Phạm vi

Trong phạm vi: các file ở bảng mục 3; `client/api-error.ts` và test; `scripts/gen-api.mjs`; `generated/openapi.ts` (chỉ qua `pnpm gen:api`); fixture catalog cho contract mới; `package.json`, `pnpm-lock.yaml`; `vitest.config.ts` (coverage include file mới, bỏ `server/http.ts`); `COVERAGE_MANIFEST` trong `scripts/check-module-boundaries.ts` (`server/http.ts` → `server/backend-client.ts`, thêm file mới được collect); `docs/canonical/architecture/api-integration.md` (pin, client, session/cookie, map lỗi), `docs/canonical/architecture/README.md` nếu đoạn SSR/HTTP đổi.

Ngoài phạm vi: `client/fetcher.ts`, `client/runtime.ts`, `AuthRuntimeProvider`, auth store và mọi endpoint ngoài catalog (thuộc 50–53); MSW và wishlist ([55](../55-mock-boundary-real-backend-e2e/spec.md)); đọc `nameEn`, `SalePrice` hay field mới nào khác lên UI; `next.config.ts`.

`allow-test-changes: true` chỉ cho: `server/http.test.ts` chuyển thành `server/backend-client.test.ts`, `server/catalog.test.ts` (seam fetch đổi từ `(url, init)` sang `Request`), fixture `CategoryTreeNodeDto` trong `catalog.mapper.test.ts` và `e2e/support/catalog-fixtures.ts`, thêm case vào `client/api-error.test.ts`. Ý nghĩa assertion cũ giữ nguyên: URL, query, không cookie/Authorization trên server, timeout, `NETWORK_ERROR`/`REQUEST_TIMEOUT`/`INVALID_RESPONSE`, rethrow lỗi Next.

## Acceptance criteria

- [ ] `scripts/gen-api.mjs` pin Contract Version mới nhất lúc bắt đầu Ticket; `pnpm gen:api` rồi `git diff --exit-code src/integrations/backend/generated` sạch (job `openapi-contract` của CI xanh).
- [ ] Endpoint catalog gọi qua `BackendClient` với path có kiểu từ `paths`; `grep -rn "apiClient\|API_BASE_URL\|serverGet" src/integrations/backend/endpoints/catalog*.ts src/integrations/backend/server` rỗng; không còn `server/http.ts`.
- [ ] Một cài đặt catalog (`createCatalogApi`) dùng cho cả browser và server; tên export mà module đang import không đổi, `pnpm lint:boundaries` xanh, không file nào trong `src/modules` phải sửa.
- [ ] Test `client/backend-client.test.ts` (Vitest + MSW server, theo testing rule): gắn Bearer khi có token, không gắn khi không có; 401 → đúng một refresh → thử lại một lần thành công; ba request 401 đồng thời → đúng một `POST /api/v1/auth/refresh`, cả ba thử lại; retry vẫn 401 → `UNAUTHENTICATED`, không refresh lần hai; refresh 401 → session `null` và `onSessionExpired` được gọi một lần; refresh 429 → session giữ nguyên; path `/api/v1/auth/*` không kích hoạt refresh; refresh request không body và dùng `credentials: 'same-origin'`; POST có body gửi lại đúng body khi retry.
- [ ] Test cách ly SSR: hai `createServerBackendClient` với hai `SessionStore` khác nhau chạy song song, header của mỗi request chỉ chứa token của chính nó; client không truyền session thì không có `Authorization` và không cookie; refresh không bao giờ chạy trên server.
- [ ] Test map lỗi: `ErrorResponseDto` cho 400 (message mảng), 401, 403, 404, 409, 422, 429, 500, 503 → đúng `code`, `messages`, `requestId`; envelope MSW cũ giữ code; body lạ → `UNKNOWN_ERROR`; mạng, timeout, hủy, JSON hỏng → code tương ứng.
- [ ] `grep -rn "localStorage\|sessionStorage" src/integrations/backend/client` rỗng; client mới không import gì dưới `mocks/` hay `testing/`.
- [ ] Không đổi hành vi: `pnpm test:e2e:production` và Playwright chromium (`pnpm exec playwright test --project=chromium e2e/catalog.spec.ts e2e/pdp.spec.ts e2e/search.spec.ts e2e/home.spec.ts`) xanh như trước.
- [ ] `docs/canonical/architecture/api-integration.md` mô tả client mới, cookie refresh theo Backend (path, SameSite, SSR không có cookie) và bảng map lỗi; câu "Pin catalog không chứng minh checkout/auth đã cutover" vẫn đúng.
- [ ] `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test`, `pnpm test:coverage`, `pnpm build` xanh.

## Kiểm tra

- Focused: `pnpm exec vitest run src/integrations/backend`, `pnpm exec eslint src/integrations/backend`.
- Contract: `pnpm gen:api && git diff --exit-code src/integrations/backend/generated`.
- Root: `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test`, `pnpm test:coverage`, `pnpm build`.
- Browser: `pnpm build && pnpm test:e2e:production`; Playwright chromium cho các spec catalog ở trên.
- Không bắt buộc Backend thật trong ticket này; project Playwright trên Backend local thuộc [55](../55-mock-boundary-real-backend-e2e/spec.md).

## Ghi chú/rủi ro

- Guard agent hiện mở mọi path và lệnh (`.claude/agent-guard.json`). `approved` ghi các file cấu hình, lockfile, generated và lệnh cài dependency mà ticket cần, để vẫn chạy được nếu guard siết lại.
- Cookie `Secure` trên `http://`: trình duyệt chỉ nhận ở `localhost` (secure context). Test transport không phụ thuộc điều này; Playwright trên Backend thật dùng `localhost` ([55](../55-mock-boundary-real-backend-e2e/spec.md)).
- SSR có session: với cookie `Path=/api/v1/auth; SameSite=Strict`, request trang không mang refresh token. Client chỉ cho phép truyền session theo request; trang cần đăng nhập render ở client hay Backend đổi cookie là quyết định của [50](../../todo/50-auth-session-real-api/spec.md).
- Giỏ Khách vãng lai của Backend dùng header `X-Cart-Session`, không phải cookie, và header này không có trong OpenAPI. Client cho phép truyền header theo request (`params.header` hoặc `headers` của `openapi-fetch`); cách dùng thuộc [51](../../todo/51-server-cart/spec.md).

## Comments
