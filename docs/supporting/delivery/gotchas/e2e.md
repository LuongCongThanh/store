# Gotchas: E2E và Playwright

- **`e2e/search.spec.ts` (header search) lỗi JSON ngẫu nhiên với 4 worker ngay sau `pnpm build`, cả trên `dev`** — cause: dev server biên dịch nguội route lúc nhiều worker cùng gọi. Fix: chạy lại khi cache đã ấm rồi mới ghi bằng chứng; không sửa code vì lỗi này. (62-json-ld-search-target)
