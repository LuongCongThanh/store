## 62-json-ld-search-target (2026-12-23, full, 1 slices)

- `e2e/search.spec.ts` chập chờn lúc dev server biên dịch nguội sau `pnpm build` (test header search, lỗi JSON khi 4 worker), có cả trên `dev` (A/B); ghi bằng chứng E2E khi cache đã ấm.
- Gate có bước build: phải đặt biến môi trường như CI mỗi lần chạy, kể cả lần chạy lại.

## 58-flaky-backend-client-abort-test (2026-12-23, full, 1 slices)

- Vitest 4 không có `--repeat`; script lặp gọi qua `shell: true` trên Windows làm `-t "…"` bị tách và chạy gần cả bộ test. Gọi thẳng `node node_modules/vitest/vitest.mjs`, kiểm số file mỗi lượt.
- Treo ngẫu nhiên do GC: probe với `NODE_OPTIONS=--expose-gc` và `gc()` biến lỗi hiếm thành lỗi chắc chắn.
- `pnpm build` cục bộ đỏ vì file env cục bộ bật MSW; chạy gate với biến môi trường như CI.
- `docs:check` từ chối đường dẫn file đã xoá (probe tạm) trong evidence.

## 63-git-tests-ignore-hook-env (2026-12-23, full, 1 slices)

- Lệnh tái hiện của ticket ghi vào repo thật; chạy đỏ với `GIT_DIR` trỏ repo mồi.
- Commitlint chặn đường dẫn `.claude/...` trong commit message vì chứa tên tool; không ghi đường dẫn đó trong message hay PR.
- Worktree chưa `pnpm install` thiếu `.husky/_` nên bỏ qua hook; probe phải cài trước.
- Bằng chứng thu lại phải format trước khi gate chạy `docs:check`.

## 60-catalog-listing-results (2026-12-20, full, 2 slices)

- Cổng 3000 đã bận khi chạy Playwright.
- Kiểm tra cổng dev và URL production trước khi chạy gate.

## 49-catalog-real-api-acceptance (2026-12-20, full, 1 slices)

- Lần đầu API sản phẩm trả 500 dù health trả 200.
- Kiểm tra dữ liệu và dịch vụ ảnh trước khi tạo sản phẩm test.
