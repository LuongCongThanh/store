# Plan 85: E2E tìm kiếm ổn định khi dev server biên dịch nguội

Branch: `fix/85-search-e2e-cold-start-flake` (từ `dev`). Một PR, không đổi code app. Bản chi tiết: `.delivery/tickets/85-search-e2e-cold-start-flake/85-search-e2e-cold-start-flake-plan.md`.

## Nguyên nhân

- URL vẫn là `/vi/home`: route `/vi/search` biên dịch lần đầu lâu hơn 5 s mà `toHaveURL` chờ. Phím Enter vẫn được nhận, nên chờ hydrate như ticket đoán không sửa được.
- `Unexpected end of JSON input`: `next dev` đọc rồi ghi đè `prerender-manifest.json` cho mỗi route vừa biên dịch, không khóa. Hai route biên dịch cùng lúc thì một bên có thể đọc file đang rỗng.

## Các bước

1. [x] Tái hiện triệu chứng 1 trên dev server nguội.
2. [x] Bắt được lượt đọc file rỗng của triệu chứng 2.
3. [x] `e2e/support/warm-routes.ts` cùng test, khai báo `globalSetup` trong `playwright.config.ts`.
4. [x] 5 lượt sau `pnpm build` với 1 worker, 5 lượt với số worker mặc định.
5. [x] Gate, review, report, sửa gotcha E2E.

## Seams kiểm thử

- Unit: `warmRoutes` (đủ route, mỗi lúc một route, route lỗi thì dừng).
- E2E: `e2e/search.spec.ts`, không sửa.

## Rủi ro

- Mỗi lượt `pnpm test:e2e` mất thêm thời gian biên dịch ba route, kể cả khi chỉ chạy một spec khác.
- Các spec khác mở những route chưa được biên dịch trước nên vẫn có thể đỏ khi nguội.
