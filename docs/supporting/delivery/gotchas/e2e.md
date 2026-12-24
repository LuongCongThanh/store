# Gotchas: E2E và Playwright

- **`e2e/search.spec.ts` (header search) lỗi JSON ngẫu nhiên với 4 worker ngay sau `pnpm build`, cả trên `dev`** — cause: dev server biên dịch nguội route lúc nhiều worker cùng gọi. Fix: chạy lại khi cache đã ấm rồi mới ghi bằng chứng; không sửa code vì lỗi này. (62-json-ld-search-target)
- **Lỗi trên không chỉ ở `search` và không chỉ sau build: `catalog`, `pdp`, `search`, `home` với 4 worker đỏ ngẫu nhiên 1–17 test mỗi lần, cả trên `dev` HEAD và trong worktree mới (`.next` trống)** — cause như trên (`SyntaxError: Unexpected end of JSON input` trong log dev server). Fix: chạy gate và ghi bằng chứng với `CI=true` (1 worker như CI), rồi đọc JSON để chắc không test nào chỉ xanh nhờ retry. (86-api-contract-bump)
