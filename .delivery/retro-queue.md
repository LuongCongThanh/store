## 62-json-ld-search-target (2026-12-23, full, 1 slices)

- `e2e/search.spec.ts` chập chờn lúc dev server biên dịch nguội sau `pnpm build` (test header search, lỗi JSON khi 4 worker), có cả trên `dev` (A/B); ghi bằng chứng E2E khi cache đã ấm.
- Gate có bước build: phải đặt biến môi trường như CI mỗi lần chạy, kể cả lần chạy lại.

## 60-catalog-listing-results (2026-12-20, full, 2 slices)

- Cổng 3000 đã bận khi chạy Playwright.
- Kiểm tra cổng dev và URL production trước khi chạy gate.

## 49-catalog-real-api-acceptance (2026-12-20, full, 1 slices)

- Lần đầu API sản phẩm trả 500 dù health trả 200.
- Kiểm tra dữ liệu và dịch vụ ảnh trước khi tạo sản phẩm test.
