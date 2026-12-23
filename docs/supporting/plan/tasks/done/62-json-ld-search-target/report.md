# Report 62

- **PR:** #263
- **Ngày merge:** 2026-12-23

## Đã làm

- `src/app/[locale]/(shop)/layout.tsx`: `SearchAction.target` của `WebSite` JSON-LD thành `${origin}/${locale}/search?q={search_term_string}`; `url` dùng cùng origin.
- `src/shared/config/env.ts`: thêm `readSiteOrigin()`, đọc `NEXT_PUBLIC_SITE_URL` (repo đã bắt buộc và validate biến này), bỏ `/` cuối, mặc định `http://localhost:3000` như `metadataBase`.
- Test mới `src/app/[locale]/(shop)/layout.test.tsx` đọc thẻ `application/ld+json` cho `vi` và `en`; thêm hai test `readSiteOrigin` vào `src/shared/config/env.test.ts`.

Nguyên nhân gốc: `layout.tsx` ghi cứng `/products` (trang không đọc `q`) và origin `https://antigravity.store`.

## Lệch so với spec và rủi ro còn lại

- Repo đã có `NEXT_PUBLIC_SITE_URL`, nên JSON-LD không còn ghi cứng `antigravity.store`; production phải đặt biến này đúng origin thật (`parseEnv` đã chặn khi thiếu).
- `url` của `WebSite` cũng đổi sang origin từ env để hai URL cùng origin.
- `metadataBase` của `src/app/layout.tsx` vẫn đọc `process.env` trực tiếp; không đổi.
- `e2e/search.spec.ts` chập chờn khi dev server biên dịch nguội (sau `pnpm build`): test header search tới `/vi/home` trước khi trang hydrate, và với 4 worker có `SyntaxError: Unexpected end of JSON input` khi SSR `/vi/search`. A/B xen kẽ cho thấy layout bản `dev` đỏ y như vậy; CI không chạy spec này. Ngoài phạm vi, đề xuất ticket riêng (`evidence/62-json-ld-search-target/logs/e2e-search-flake.md`).

## Test cũ đã chạm

Không sửa test cũ (`allow-test-changes: false`); `env.test.ts` chỉ thêm khối `readSiteOrigin`.

## Kiểm tra

- `pnpm exec vitest run "src/app/[locale]/(shop)/layout.test.tsx" src/shared/config/env.test.ts`: 23/23 xanh; test layout đỏ 2/2 trước khi sửa.
- `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm docs:check`, `pnpm build`: xanh (gate `.delivery/62-json-ld-search-target/logs/gate/verify/summary.md`). `pnpm build` chạy với biến môi trường như CI.
- `pnpm format:check`: xanh trừ `.claude/settings.local.json`, file cục bộ của máy bị git ignore toàn cục, không thuộc ticket.

## Acceptance criteria: chạy tay

- AC1: dev server với `NEXT_PUBLIC_SITE_URL=http://127.0.0.1:3000`: `/vi/search?q=ao` và `/en/search?q=ao` có đúng một thẻ JSON-LD, `target` là `http://127.0.0.1:3000/{locale}/search?q={search_term_string}`.
- AC3: `pnpm exec playwright test e2e/search.spec.ts --project=chromium --workers=1`: 4/4 xanh ngay lần đầu (cache ấm), gồm `/vi/search?q=giay chay bo` liệt kê "Running Shoe Alpha" và trạng thái rỗng cho từ khoá không khớp.

Bằng chứng: `evidence/62-json-ld-search-target/INDEX.md`, `logs/ssr-json-ld.md`, `logs/e2e-search-flake.md`.

## Đề xuất cho môi trường
