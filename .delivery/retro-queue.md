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
