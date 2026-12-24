# E2E flaky khi chạy song song (4 worker) — 2026-12-24

Lệnh: pnpm exec playwright test e2e/{catalog,pdp,search,home}.spec.ts --project=chromium

- dev HEAD b15244f run 1: 1 failed 18 passed (20.3s) — e2e/catalog.spec.ts:28:3 › Catalog browse
- dev HEAD b15244f run 2: 1 failed 18 passed (22.1s) — e2e/catalog.spec.ts:4:3 › Catalog browse
- dev HEAD b15244f run 3: 1 failed 18 passed (19.7s) — e2e/catalog.spec.ts:4:3 › Catalog browse
- branch, 4 worker: 3 lần lần lượt 16, 1, 2 test đỏ, khác nhau mỗi lần; một lần 19/19 xanh; log server: `SyntaxError: Unexpected end of JSON input` khi biên dịch route
- branch --workers=1 run 1: 19 passed (23.6s)
- branch --workers=1 run 2: 19 passed (23.6s)
