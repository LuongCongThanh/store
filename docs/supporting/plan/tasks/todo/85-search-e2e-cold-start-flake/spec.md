---
status: ready-for-agent
blocked-by: []
pr:
kind: refactor
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: true
---

# Spec 85: E2E tìm kiếm ổn định khi dev server biên dịch nguội

Branch: `fix/85-search-e2e-cold-start-flake`

Cross-repo blocked by: —

## Problem Statement

`e2e/search.spec.ts` (Chromium, dev server và harness catalog của Playwright) đỏ ngẫu nhiên khi dev server biên dịch nguội, ví dụ ngay sau `pnpm build` ghi lại `.next`. Ticket 62 ghi hai triệu chứng ([bằng chứng](../../../../../../evidence/62-json-ld-search-target/logs/e2e-search-flake.md)):

- Cả khi `--workers=1`: test đầu tiên mở `/vi/home` mất khoảng 30 s để biên dịch; phím Enter tới ô tìm kiếm trước khi header hydrate, nên URL vẫn là `/vi/home` và `toHaveURL` hết hạn.
- Với 4 worker: dev server log `SyntaxError: Unexpected end of JSON input` tại `JSON.parse` khi SSR `/vi/search`; trang hiện overlay lỗi của Next.js thay vì kết quả.

A/B xen kẽ trên ticket 62 cho thấy layout bản `dev` đỏ y như vậy, nên lỗi có trước ticket đó. CI không chạy spec này (CI chỉ chạy `pnpm run test:e2e:production`), nhưng gate verify cục bộ của mọi ticket chạm luồng tìm kiếm đều gặp.

## Solution

Tìm nguyên nhân gốc của từng triệu chứng trước khi sửa.

- Triệu chứng hydrate: spec chờ một tín hiệu header đã tương tác được (hành vi người dùng thấy, không phải thời gian chờ cố định) trước khi gõ và nhấn Enter.
- Triệu chứng JSON: xác định response nào tới `JSON.parse` với body rỗng (harness catalog, `backend-client` hay lớp gọi API của trang tìm kiếm). Nếu lỗi nằm ở code app, sửa ở đó và thêm test ở seam gần nhất.

`allow-test-changes: true` chỉ cho `e2e/search.spec.ts` và `e2e/support/`; không đổi test khác.

## Acceptance criteria

- [ ] Ngay sau `pnpm build`, `pnpm exec playwright test e2e/search.spec.ts --project=chromium --workers=1` xanh 5 lượt liên tiếp, không retry.
- [ ] Cùng lệnh với số worker mặc định xanh 5 lượt liên tiếp; log dev server không còn `Unexpected end of JSON input`.
- [ ] Không tăng timeout của test hay của `expect`, không thêm `waitForTimeout`, để làm cách sửa.
- [ ] Report ghi nguyên nhân gốc của hai triệu chứng kèm bằng chứng trước và sau khi sửa.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check` xanh.

## Comments

- 2026-12-23: Người dùng chuyển sang `ready-for-agent`. Giao sau 86 (cùng sửa `e2e/support/`), rebase lên `dev` sau khi 86 merge.
