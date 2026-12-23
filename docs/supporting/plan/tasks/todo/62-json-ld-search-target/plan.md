# Plan 62 — JSON-LD tìm kiếm của site trỏ tới `/search`

Branch `fix/62-json-ld-search-target` từ dev. Một PR, không breaking change.

## Phạm vi

- `src/app/[locale]/(shop)/layout.tsx`: `SearchAction.target` thành `${origin}/${locale}/search?q={search_term_string}`; `url` của `WebSite` dùng cùng origin.
- `src/shared/config/env.ts`: thêm `readSiteOrigin()`, đọc `NEXT_PUBLIC_SITE_URL` (đã bắt buộc và validate trong `parseEnv`), bỏ `/` cuối, mặc định `http://localhost:3000` như `metadataBase` của root layout.
- Test mới `src/app/[locale]/(shop)/layout.test.tsx`; thêm test `readSiteOrigin` vào `env.test.ts` (không sửa test cũ).
- Không đổi `metadataBase` của `src/app/layout.tsx`.

## Seams kiểm thử

- `layout.test.tsx`: render layout bằng `renderToStaticMarkup` (Header, Footer mock), đọc thẻ `application/ld+json`, kiểm `target` cho `vi` và `en`. Đỏ trước khi sửa.
- `env.test.ts`: `readSiteOrigin` bỏ `/` cuối và dùng mặc định khi biến rỗng.
- `e2e/search.spec.ts` (Chromium) cho `/vi/search?q=`; SSR thật trên dev server đọc JSON-LD hai locale.

## Các bước

1. [x] Viết `layout.test.tsx` (đỏ), thêm `readSiteOrigin`, sửa layout.
2. [x] Thêm test `readSiteOrigin`.
3. [x] Chạy E2E search và kiểm SSR trên dev server.
4. [x] Chạy `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`.

## Rủi ro

- Production phải đặt `NEXT_PUBLIC_SITE_URL` đúng origin thật; `parseEnv` đã chặn build khi thiếu biến. JSON-LD không còn ghi cứng `antigravity.store`.
