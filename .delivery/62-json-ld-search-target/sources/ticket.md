---
status: ready-for-agent
blocked-by: []
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 62: JSON-LD tìm kiếm của site trỏ tới `/search`

Branch: `fix/62-json-ld-search-target`

Work Item: `P0-FND-SF-SEO` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`).

## Problem Statement

`src/app/[locale]/(shop)/layout.tsx` khai báo `SearchAction` của `WebSite` JSON-LD với `target: https://antigravity.store/${locale}/products?q={search_term_string}`. `/products` không đọc `q` (chỉ `useProductSearchListing` của `/search` đọc), nên ô tìm kiếm trên kết quả Google dẫn tới danh sách không lọc.

## Solution

Đổi `target` thành `/${locale}/search?q={search_term_string}`. Lấy origin của site từ cấu hình môi trường nếu repo đã có biến cho nó; nếu chưa có thì giữ origin hiện tại và ghi lại trong report.

## Acceptance criteria

- [ ] JSON-LD render ra `.../{locale}/search?q={search_term_string}` cho cả `vi` và `en`.
- [ ] Test của `(shop)/layout.tsx` đọc thẻ `application/ld+json` và kiểm `target`.
- [ ] Mở `/vi/search?q=<từ khoá>` cho kết quả lọc theo từ khoá.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check` xanh.
