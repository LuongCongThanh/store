---
status: todo
blocked-by: []
pr:
kind: refactor
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 87: Bật lại job CI production-browser

Branch: `chore/87-resume-production-browser-ci`

Cross-repo blocked by: —

## Problem Statement

Ngày 2026-12-24, người dùng quyết định tạm tắt job `production-browser` ("Production browser (Chromium)") trong `.github/workflows/ci.yml` vì chưa ưu tiên. Job có `if: false`, nên GitHub báo skipped và required check của `dev` vẫn qua. Job `build` ("Production build", gồm `pnpm check:no-msw`) vẫn chạy.

Trong lúc job tắt, CI không chạy E2E nào: đây là job duy nhất chạy Playwright (`pnpm run test:e2e:production`, các spec trong `e2e/production/`: PWA, runtime, mock boundary, home scene). Một hồi quy ở Serwist, service worker hoặc ranh giới MSW của bản build chỉ lộ ra khi có người chạy các spec này ở máy.

## Solution

Người dùng chọn thời điểm bật lại và chuyển ticket sang `ready-for-agent`. Khi làm:

1. Bỏ `if: false` và comment tạm tắt ở job `production-browser`.
2. Bỏ nửa câu "đang tạm tắt" trong `README.md`.
3. Nếu bản build hiện tại làm đỏ spec production, sửa nguyên nhân hoặc tách ticket riêng; không tắt lại job để PR qua.

## Acceptance criteria

- [ ] Job `production-browser` chạy trên PR và xanh.
- [ ] Artifact `production-playwright-results` do `actions/upload-artifact@v7` tạo tải về và mở được.
- [ ] `README.md` không còn nói job đang tạm tắt.
- [ ] `pnpm test` (gồm `scripts/ci-env.test.ts`) và `pnpm docs:check` pass.

## Comments

- 2026-12-28: Thêm tiêu chí kiểm artifact, chuyển từ [ticket 57](../../done/57-major-dependency-upgrades/spec.md) theo quyết định của người dùng: ticket đó đổi `upload-artifact` từ v4 lên v7 trong lúc job này tắt, nên CI chưa chạy bước upload với v7.
