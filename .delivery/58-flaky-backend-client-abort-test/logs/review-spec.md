# Review Spec — 58 (mode main, lượt 1; base HEAD d73be5d)

Nguồn: spec, plan, `review-spec.diff`, `review-test-titles.txt`, `check-ac-trace` OK.

| AC   | Assertion                                                                                                 | Kết quả mong đợi                                                               | Quan sát thế nào                               |
| ---- | --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ | ---------------------------------------------- |
| AC01 | `backend-client.test.ts` "ends on its timeout or a caller abort even when the fetch never sees the abort" | fetch không nghe abort vẫn cho `REQUEST_TIMEOUT` rồi `REQUEST_CANCELED`        | đỏ trên code gốc (treo 10 s), xanh sau khi sửa |
| AC01 | `evidence/…/logs/ac01-repeat.md`                                                                          | 200 lượt `vitest run` liền, 0 lỗi, test chậm nhất dưới 1 s                     | script lặp, đọc JSON reporter từng lượt        |
| AC02 | "maps a signal aborted before the request starts to REQUEST_CANCELED" (2 ca)                              | huỷ trước khi request bắt đầu → `REQUEST_CANCELED`, cả lý do mặc định và chuỗi | `rejects.toMatchObject({ status: 0, code })`   |
| AC02 | test gốc "maps its own timeout to REQUEST_TIMEOUT and a caller abort to REQUEST_CANCELED"                 | timeout của client → `REQUEST_TIMEOUT`; người gọi huỷ → `REQUEST_CANCELED`     | assertion gốc giữ nguyên                       |
| AC03 | diff `vitest.config.ts` (không đổi); `GUARD_TIMEOUT_MS = 1_000`                                           | `testTimeout` 10 s không đổi; chốt chặn chỉ áp cho request bị huỷ              | `git diff origin/dev -- vitest.config.ts` rỗng |

Không có finding. Ghi chú: nguyên nhân khác giả thuyết của ticket (GC, không phải thứ tự huỷ); việc sửa vẫn nằm trong mục 3 của Solution (lỗi ở `backend-client.ts`), ghi ở spec Q1 và report.
