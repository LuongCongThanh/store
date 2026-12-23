---
status: done
blocked-by: [54-api-client-foundation]
pr: #188
kind: refactor
approved:
  files:
    - package.json
    - .gitignore
    - public/mockServiceWorker.js
    - eslint.config.mjs
    - playwright.config.ts
    - playwright.real-backend.config.ts
    - e2e/support/playwright-base.ts
    - .github/workflows/ci.yml
    - src/shared/lib/env.ts
  commands:
    - pnpm build
    - pnpm check:no-msw
    - pnpm exec msw init public --save=false
    - pnpm test:e2e:real-backend
    - pnpm test:e2e:production
retro-turns:
allow-test-changes: true
---

# Spec 55: Ranh giới MSW và Playwright trên Backend thật

Branch: `chore/55-mock-boundary-real-backend-e2e`

Cross-repo blocked by: —

Work Item: `P0-FND-SF-MOCK` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`). Mở khoá điều kiện Feature Done "không MSW trong code path phát hành" và "test trên Backend thật" cho F04, F06, F08, F09, F11 (workspace `docs/business-implementation/features.md`).

## Problem Statement

Không có gì bảo đảm build production không chứa MSW:

- `adapters/browser.ts` và `adapters/server.ts` chặn `import()` của `testing/msw-browser` và `testing/msw-server` bằng `IS_API_MOCKING`. Đây là biến export từ `env/config.ts`, không phải so sánh literal ngay trong `if`. Webpack vẫn tạo chunk cho `import()` dù build với `NEXT_PUBLIC_API_MOCKING=false`, nên handler và fixture vẫn có trong output.
- `public/mockServiceWorker.js` được commit và được phục vụ ở production. `package.json` đặt `msw.workerDirectory: ["public"]`.
- Không check tự động nào trên output build. `src/shared/lib/env.ts` cho phép `NEXT_PUBLIC_API_MOCKING=true` khi `NODE_ENV=production`.
- Không có lint rule chặn code production import `mocks/` hoặc `testing/` của `src/integrations/backend`.

Playwright chưa bao giờ chạy với Backend thật. `playwright.config.ts` (dev, MSW bật) và `playwright.production.config.ts` đều khởi động harness `e2e/support/catalog-server.ts` làm `API_ORIGIN`. `webServer` là cấu hình cấp file, nên không thêm được một project dùng Backend thật vào hai file này.

Wishlist chưa có endpoint Backend và chỉ chạy trên MSW. Quyết định ngày 2026-12-01 (workspace `features.md`, F23): **không ẩn**; wishlist sẽ được nối API sau, khi có user story và contract. Ticket này không đụng wishlist; trong build production wishlist vẫn hiện nhưng không gọi được Backend cho tới ticket tích hợp đó.

## Solution

### 1. MSW chỉ ở development và test

- Mỗi `import()` tới module MSW nằm trong `if (process.env.NEXT_PUBLIC_API_MOCKING === 'true')`, viết literal ngay tại `if` đó, để parser webpack bỏ nhánh chết trước khi dựng chunk. Áp dụng cho `adapters/browser.ts` và `adapters/server.ts`. `IS_API_MOCKING` trong `env/config.ts` đổi thành so sánh literal `process.env.NEXT_PUBLIC_API_MOCKING === 'true'` và bỏ nhánh `VITE_API_MOCKING`.
- `src/shared/lib/env.ts`: `NODE_ENV=production` kèm `NEXT_PUBLIC_API_MOCKING=true` thì `next build/start` dừng, thông báo nêu tên biến. Có test cho schema.
- Worker file: bỏ `public/mockServiceWorker.js` khỏi git, thêm vào `.gitignore`, bỏ khoá `msw.workerDirectory` trong `package.json`. Thêm script `predev` chạy `msw init public --save=false` và `prebuild` xoá `public/mockServiceWorker.js` nếu có. Playwright dev config chạy `pnpm dev` nên vẫn có worker; Vitest dùng `msw/node`, không cần file này.
- `eslint.config.mjs`: thêm `no-restricted-imports` cấm `msw`, `msw/*`, `@/integrations/backend/mocks/*` và `@/integrations/backend/testing/*` trong `src/**`. Ngoại lệ: chính thư mục `mocks/` và `testing/`, `src/integrations/backend/adapters/{browser,server}.ts`, `src/testing/**`, `**/*.test.{ts,tsx}`. `e2e/**` và `scripts/**` không thuộc rule này.

### 2. Check tự động trên output build

- `scripts/check-no-msw.ts` (chạy bằng `tsx`), script `pnpm check:no-msw`. Script quét mọi file `.js` dưới `.next/static` và `.next/server`, fail khi gặp một trong các chuỗi `mockServiceWorker`, `[MSW]`, `msw/browser`, `msw/node`, `@mswjs/interceptors`, `setupWorker`, `setupServer`; fail khi `public/mockServiceWorker.js` tồn tại; fail khi không có `.next/BUILD_ID` (chưa build). Output liệt kê file và chuỗi tìm thấy. Danh sách chuỗi là một hằng export để test dùng lại.
- `scripts/check-no-msw.test.ts`: dựng thư mục tạm, kiểm từng chuỗi bị phát hiện, thư mục sạch thì pass, và báo lỗi khi thiếu build.
- CI: job `build` chạy `pnpm check:no-msw` ngay sau `pnpm run build`; job `production-browser` cũng vậy.
- Trước khi sửa adapters, chạy build và check trên `dev` hiện tại, ghi vào `report.md` là check **fail** (bằng chứng check bắt được lỗi thật). Sau khi sửa, ghi lại lần chạy pass.

### 3. Playwright trên Backend local

- `playwright.real-backend.config.ts`: một project `real-backend` (Desktop Chrome), `testDir: './e2e/real-backend'`. Bắt buộc biến `E2E_BACKEND_ORIGIN` (ví dụ `http://localhost:8080`); thiếu biến thì config ném lỗi nêu tên biến.
- `webServer` chỉ chạy app: `pnpm start --port 3102` trên build có sẵn, giống production config. Env: `API_ORIGIN=$E2E_BACKEND_ORIGIN`, `NEXT_PUBLIC_API_MOCKING=false`, `NEXT_PUBLIC_SITE_URL=http://localhost:3102`. Dùng `localhost` thay `127.0.0.1`, vì cookie `refresh_token` của Backend có `Secure` và trình duyệt chỉ nhận cookie đó trên `http://localhost`. Thêm `realBackendApp: 3102` vào `E2E_PORTS` trong `e2e/support/playwright-base.ts`, dùng lại `sharedRunnerConfig` và `sharedUseOptions`.
- `globalSetup` (`e2e/real-backend/global-setup.ts`): `GET $E2E_BACKEND_ORIGIN/api/v1/health/ready` phải trả 200. Nếu không, dừng với thông báo chỉ cách khởi động Backend (workspace `mprocs`).
- `e2e/real-backend/catalog-smoke.spec.ts`:
  - `GET /api/v1/products?limit=1` qua origin Storefront trả 200, body đúng shape `PaginatedProductListResponseDto` (chứng minh rewrite tới Backend).
  - `/vi/products` render được: danh sách Backend có Sản phẩm thì tên Sản phẩm đầu tiên hiện trong HTML SSR; danh sách rỗng thì hiện empty state. Không dùng dữ liệu cố định.
  - `POST /api/v1/auth/refresh` không cookie qua origin Storefront trả 401 với body `ErrorResponseDto`.
- `playwright.config.ts` thêm `**/real-backend/**` vào `testIgnore`. `playwright.production.config.ts` chỉ đọc `./e2e/production` nên không cần sửa.
- Script `test:e2e:real-backend`: `playwright test --config=playwright.real-backend.config.ts`. Không thêm vào CI PR (CI Storefront không có Backend); suite full-stack hằng đêm thuộc workspace#01. Ghi cách chạy vào `docs/canonical/testing/strategy.md` (bảng tầng test) và `README.md` nếu README có mục lệnh test.

## Phạm vi

Trong phạm vi: `src/integrations/backend/adapters/{browser,server}.ts`, `src/integrations/backend/env/config.ts` và test, `src/shared/lib/env.ts` và test, `public/mockServiceWorker.js` (xoá khỏi git), `.gitignore`, `package.json` (scripts, bỏ khoá `msw`), `eslint.config.mjs`, `scripts/check-no-msw.ts` và test, `.github/workflows/ci.yml`, `playwright.config.ts`, `playwright.real-backend.config.ts`, `e2e/support/playwright-base.ts`, `e2e/real-backend/**`, `e2e/production/**` (assertion mới ở dưới), `docs/canonical/architecture/api-integration.md` (mục MSW boundary), `docs/canonical/testing/strategy.md`.

Ngoài phạm vi: xoá handler hay fixture MSW của auth, cart, checkout, orders (thuộc [50](../../todo/50-auth-session-real-api/spec.md)–[53](../../todo/53-order-history-cancel/spec.md)); mọi thay đổi wishlist (tích hợp API sau, F23); seed dữ liệu Backend; chạy suite real-backend trong CI.

`allow-test-changes: true` chỉ cho: `src/integrations/backend/env/config.test.ts` (bỏ case `VITE_API_MOCKING`), `adapters/server.test.ts` nếu seam env đổi.

## Acceptance criteria

- [ ] `report.md` có output `pnpm check:no-msw` trên build của `dev` trước khi sửa (fail, liệt kê file) và sau khi sửa (pass).
- [ ] `pnpm build && pnpm check:no-msw` pass. CI chạy check này trong job `build` và `production-browser`.
- [ ] `NODE_ENV=production NEXT_PUBLIC_API_MOCKING=true pnpm build` thất bại, thông báo nêu `NEXT_PUBLIC_API_MOCKING`; ghi lệnh và output vào `report.md`.
- [ ] `git ls-files public/mockServiceWorker.js` rỗng; `pnpm dev` vẫn tạo file và luồng MSW dev chạy như trước (`pnpm exec playwright test --project=chromium` trên config dev xanh).
- [ ] Import `@/integrations/backend/mocks/handlers` từ một file trong `src/modules` làm `pnpm lint` lỗi (kiểm bằng một file tạm, không commit, ghi vào `report.md`).
- [ ] Build production: `/mockServiceWorker.js` trả 404, có assertion trong `e2e/production/` (spec mới `mock-boundary.spec.ts`).
- [ ] Dev với mock: mọi luồng MSW hiện có (kể cả wishlist) chạy như trước, test hiện có xanh, không sửa.
- [ ] `E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend` xanh trên Backend local đang chạy; thiếu biến hoặc Backend không ready thì dừng với thông báo rõ. Ghi môi trường, Contract Version của Backend và kết quả vào `report.md`.
- [ ] `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test`, `pnpm build`, `pnpm test:e2e:production` xanh.

## Kiểm tra

- Focused: `pnpm exec vitest run scripts/check-no-msw.test.ts src/shared/lib src/integrations/backend/env src/integrations/backend/adapters`.
- Build: `pnpm build && pnpm check:no-msw`; `pnpm test:e2e:production`.
- Dev browser: `pnpm exec playwright test --project=chromium`.
- Backend thật: khởi động Backend local (`mprocs` ở workspace), rồi `pnpm build && E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend`.
- Root: `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test`.

## Ghi chú/rủi ro

- Guard agent hiện mở mọi path và lệnh. `approved` ghi các file cấu hình, CI và lệnh mà ticket cần, để vẫn chạy được nếu guard siết lại.
- Chuỗi trong check có thể khớp nhầm thư viện khác. Gặp trường hợp đó thì thu hẹp chuỗi và ghi lý do vào `report.md`; không thêm allowlist theo đường dẫn file.
- `prebuild` xoá file do `predev` sinh ra. Chạy `pnpm dev` lại sau một lần build local là có lại file.
- Wishlist (F23) chỉ chạy trên MSW: sau ticket này, build production hiện wishlist nhưng không có Backend. Ticket tích hợp API wishlist phải xong trước go-live.

## Comments
