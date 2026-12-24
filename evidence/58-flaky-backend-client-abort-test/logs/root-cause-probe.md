# Nguyên nhân: GC thu gom signal của request đang chờ

Một file probe tạm đặt cạnh `src/shared/api/backend-client.test.ts` (đã xoá, không commit), Node 24.22.1, Vitest 4.1.12, 2026-12-23. Handler MSW trả `new Promise<never>(() => undefined)` như test gốc. Mỗi vòng: request `timeoutMs: 20`, rồi request không timeout bị `controller.abort()`; mỗi request chờ tối đa 2 s trước khi bị tính là treo.

| Lần chạy                                                                    | Code gốc                                 | Code sau khi sửa                    |
| --------------------------------------------------------------------------- | ---------------------------------------- | ----------------------------------- |
| 200 vòng, không ép GC                                                       | 198 đúng mã, 2 vòng request timeout treo | 200/200 đúng mã                     |
| 40 vòng, `NODE_OPTIONS=--expose-gc`, `gc()` sau khi request timeout bắt đầu | 40/40 request timeout treo               | 40/40 đúng mã, vòng chậm nhất 33 ms |
| 40 vòng, `gc()` trước cả request timeout lẫn `controller.abort()`           | 40/40 treo cả hai request                | 40/40 đúng mã                       |

Kiểm riêng bằng Node (`--expose-gc`), giữ signal nguồn và gắn listener vào signal của `new Request(url, { signal })`, rồi `gc()` và `abort()`: listener trên signal thường chạy; listener trên signal của `Request` không chạy. Undici chỉ trỏ từ signal nguồn tới signal của `Request` bằng `WeakRef`.

Kết luận: handler không bao giờ trả lời nên không còn gì giữ chuỗi request (signal của `Request`, request của MSW, frame của `send`). Khi GC chạy trong lúc chờ, signal của `Request` bị thu gom, timeout hay abort không tới fetch và `send` chờ mãi. Thứ tự `controller.abort()` so với lúc gọi `fetch` không phải nguyên nhân: request đã huỷ trước khi bắt đầu vẫn kết thúc đúng.

Sửa: `send` chờ fetch và việc đọc body song song với `rejectOnAbort(signal)`, một promise reject khi signal của client bị huỷ, và gỡ listener ở `finally`. Test hồi quy `ends on its timeout or a caller abort even when the fetch never sees the abort` dùng `fetch` không nghe abort: trên code gốc nó treo tới timeout 10 s của Vitest, sau khi sửa xanh trong khoảng 25 ms.
