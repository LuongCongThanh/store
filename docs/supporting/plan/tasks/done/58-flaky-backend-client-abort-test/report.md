# Report 58

- **PR:** #262
- **Ngày merge:** 2026-12-23

## Đã làm

- `src/shared/api/backend-client.ts`: `send` chờ fetch và việc đọc body song song với `rejectOnAbort(signal)`, một promise reject khi signal của request (người gọi hoặc timeout của client) bị huỷ; listener được gỡ ở `finally`. Mapping `REQUEST_TIMEOUT`/`REQUEST_CANCELED` giữ nguyên.
- `src/shared/api/backend-client.test.ts`: handler `stalledSizes` kết thúc khi request bị huỷ thay vì Promise không bao giờ xong; request bị huỷ có `timeoutMs` 1 s làm chốt chặn; thêm test huỷ trước khi request bắt đầu (lý do mặc định và lý do không phải `Error`) và test với `fetch` không nghe abort.

Nguyên nhân gốc: không phải thứ tự `controller.abort()` như ticket đoán. Signal mà `new Request(..., { signal })` tạo chỉ được signal nguồn giữ bằng `WeakRef`. Handler không bao giờ trả lời nên không còn gì giữ chuỗi request; khi GC chạy trong lúc chờ, signal đó bị thu gom, timeout hay abort không tới fetch, và `send` chờ mãi. Probe ép `gc()` trên code gốc: 40/40 vòng treo; probe 200 vòng không ép GC: 2 vòng treo.

## Lệch so với spec và rủi ro còn lại

- Ticket đề xuất sửa thứ tự huỷ; probe cho thấy nguyên nhân là GC, nên sửa việc chờ fetch trong `send` (vẫn trong mục 3 của Solution: lỗi nằm ở `backend-client.ts`).
- Vitest 4 không có `--repeat`; lặp 200 lần bằng script (ticket cho phép).
- Hành vi mới: `abort(reason)` với lý do không phải `Error` cho `REQUEST_CANCELED`; trước đây fetch reject bằng chính lý do đó và client trả `NETWORK_ERROR`. Không consumer nào truyền lý do khi huỷ.
- Fetch thua cuộc đua vẫn chạy tới khi nó tự nhận abort; `Promise.race` đã đăng ký handler nên lỗi muộn không thành unhandled rejection.

## Test cũ đã chạm

`backend-client.test.ts` > "maps its own timeout to REQUEST_TIMEOUT and a caller abort to REQUEST_CANCELED": đổi handler sang `stalledSizes` và thêm `timeoutMs` 1 s cho request bị huỷ; assertion giữ nguyên (`allow-test-changes: true`).

## Kiểm tra

- `pnpm exec vitest run src/shared/api/backend-client.test.ts`: 15/15 xanh.
- Test `fetch` không nghe abort trên code gốc: treo tới timeout 10 s của Vitest (đỏ); sau khi sửa xanh trong khoảng 25 ms.
- `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm docs:check`, `pnpm build`: xanh (gate `.delivery/58-flaky-backend-client-abort-test/logs/gate/verify/summary.md`). `pnpm build` chạy với biến môi trường như CI (`NEXT_PUBLIC_API_MOCKING=false`), vì `.env` cục bộ bật MSW.

## Acceptance criteria: chạy tay

- AC1: script lặp 200 lượt `vitest run` riêng biệt nhóm "failures without a response" trên code cuối: 1000 lần chạy test, 0 lỗi, test chậm nhất 38 ms.
- AC2: probe ép `gc()` 40 vòng (trước request timeout và trước `controller.abort()`) trên code đã sửa: mọi vòng `REQUEST_TIMEOUT` rồi `REQUEST_CANCELED`; trên code gốc 40/40 vòng treo cả hai.
- AC3: `testTimeout: 10_000` trong `vitest.config.ts` và timeout của từng test không đổi; timeout chốt chặn 1 s chỉ áp cho request bị huỷ.

Bằng chứng: `evidence/58-flaky-backend-client-abort-test/INDEX.md`, `logs/root-cause-probe.md`, `logs/ac01-repeat.md`.

## Đề xuất cho môi trường
