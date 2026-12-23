## 58-flaky-backend-client-abort-test (2026-12-23, full, 1 slices)

- Vitest 4 không có `--repeat`; script lặp gọi qua `shell: true` trên Windows làm `-t "…"` bị tách và chạy gần cả bộ test. Gọi thẳng `node node_modules/vitest/vitest.mjs`, kiểm số file mỗi lượt.
- Treo ngẫu nhiên do GC: probe với `NODE_OPTIONS=--expose-gc` và `gc()` biến lỗi hiếm thành lỗi chắc chắn.
- `pnpm build` cục bộ đỏ vì file env cục bộ bật MSW; chạy gate với biến môi trường như CI.
- `docs:check` từ chối đường dẫn file đã xoá (probe tạm) trong evidence.

## 60-catalog-listing-results (2026-12-20, full, 2 slices)

- Cổng 3000 đã bận khi chạy Playwright.
- Kiểm tra cổng dev và URL production trước khi chạy gate.

## 49-catalog-real-api-acceptance (2026-12-20, full, 1 slices)

- Lần đầu API sản phẩm trả 500 dù health trả 200.
- Kiểm tra dữ liệu và dịch vụ ảnh trước khi tạo sản phẩm test.
