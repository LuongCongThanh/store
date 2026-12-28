# Standards

Phiên chính tự review, không có người review độc lập. Đầu vào: `review-standards.diff`, `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/process/testing.md`.

- Không vi phạm bắt buộc: test nằm cạnh module trong `e2e/support/`, tên test nêu hành vi, không chờ theo thời gian cố định.
- nit: `warm-routes.test.ts` dùng `setTimeout` 10 ms trong server giả để hai request chồng nhau nếu có. Đó không phải thời gian chờ của test.
