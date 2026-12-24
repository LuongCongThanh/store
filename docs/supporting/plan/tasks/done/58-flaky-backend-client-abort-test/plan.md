# Plan 58 — Test timeout và abort của backend client không chập chờn

Branch `fix/58-flaky-backend-client-abort-test` từ dev. Một PR, không breaking change.

## Phạm vi

- `src/shared/api/backend-client.ts`: `send` chờ fetch (và đọc body) song song với một promise reject khi signal của request bị huỷ; gỡ listener khi request kết thúc. Mapping `REQUEST_TIMEOUT`/`REQUEST_CANCELED` giữ nguyên.
- `src/shared/api/backend-client.test.ts`: handler `stalledSizes` kết thúc khi request bị huỷ; request bị huỷ có `timeoutMs` 1 s làm chốt chặn; thêm test huỷ trước khi request bắt đầu và test với `fetch` không nghe abort.
- Không đổi `testTimeout` của Vitest hay timeout của từng test.

Nguyên nhân (đã tái hiện): signal do `new Request(..., { signal })` tạo chỉ được signal nguồn giữ bằng `WeakRef`. Handler không bao giờ trả lời nên không còn gì giữ chuỗi request; khi GC chạy giữa lúc chờ, signal đó bị thu gom và timeout hay abort không tới fetch. Không phải do thứ tự `controller.abort()`.

## Seams kiểm thử

- `backend-client.test.ts` với `fetch` không nghe abort: đỏ trên code cũ (treo 10 s), xanh sau khi sửa.
- Probe tạm (không commit) ép `gc()` giữa lúc chờ: 40/40 treo trước, 40/40 đúng mã sau.
- Script lặp 200 lần `vitest run` nhóm "failures without a response", ghi thời gian test chậm nhất.

## Các bước

1. [ ] Tái hiện bằng probe lặp và probe ép GC; xác định mắt xích bị thu gom.
2. [ ] Viết test `fetch` không nghe abort (đỏ), sửa `send`.
3. [ ] Đổi handler sang `stalledSizes`, thêm timeout chốt chặn và test huỷ trước khi request.
4. [ ] Lặp 200 lần; chạy `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`.

## Rủi ro

- `send` dùng chung cho browser và server: thay đổi chỉ thêm đường kết thúc sớm khi signal huỷ; fetch thật vẫn nhận signal như trước.
- Fetch thua cuộc đua vẫn chạy tới khi nó tự nhận abort; `Promise.race` đã đăng ký handler nên lỗi muộn không thành unhandled rejection.
