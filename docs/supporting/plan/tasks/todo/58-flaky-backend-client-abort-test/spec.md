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

# Spec 58: Test timeout và abort của backend client không chập chờn

Branch: `fix/58-flaky-backend-client-abort-test`

Work Item: `P0-FND-SF-FLAKY` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`).

## Problem Statement

`src/shared/api/backend-client.test.ts` > "backend client: failures without a response" > "maps its own timeout to REQUEST_TIMEOUT and a caller abort to REQUEST_CANCELED" thỉnh thoảng chạy quá 10 000 ms và thất bại (CI của PR #194 ngày 2026-12-02, chạy lại thì đạt). PR đó chỉ đổi tài liệu, nên lỗi không do thay đổi code.

Handler MSW trong test trả `new Promise<never>(() => undefined)`, không bao giờ xong. Request thứ hai không có `timeoutMs`, nên chỉ kết thúc nếu việc huỷ qua `controller.abort()` tới được fetch đang chờ handler. `controller.abort()` chạy ngay sau `api.GET(...)`, trước khi middleware async của `openapi-fetch` gọi `fetch`; khi thứ tự đó lệch dưới tải, request treo tới timeout của Vitest.

## Solution

Tìm thứ tự gây treo trước khi sửa (chạy test lặp nhiều lần, ví dụ `--repeat`). Sau đó:

- Handler kết thúc khi `request.signal` bị huỷ, thay vì Promise không bao giờ xong.
- Request bị huỷ cũng có một `timeoutMs` ngắn làm chốt chặn, để lỗi hiện ra là assertion sai chứ không phải treo 10 s.
- Nếu thứ tự huỷ trong `backend-client.ts` (`AbortSignal.any([request.signal, timeout])`) là nguyên nhân, sửa code và thêm test cho trường hợp huỷ trước khi fetch bắt đầu.

## Acceptance criteria

- [ ] Test chạy lặp 200 lần liên tiếp không thất bại, không quá 1 s mỗi lần.
- [ ] Vẫn phân biệt `REQUEST_TIMEOUT` (timeout của client) với `REQUEST_CANCELED` (người gọi huỷ), kể cả khi huỷ trước khi fetch bắt đầu.
- [ ] Không tăng timeout của test để che lỗi.

## Kiểm tra

- `pnpm exec vitest run src/shared/api/backend-client.test.ts --repeat=200` (hoặc lặp bằng script).
- `pnpm typecheck`, `pnpm test`.
