# 58-flaky-backend-client-abort-test: Test timeout và abort của backend client không chập chờn — Spec

|                 |                                                                                                                                          |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket          | [58-flaky-backend-client-abort-test](../../../docs/supporting/plan/tasks/todo/58-flaky-backend-client-abort-test/spec.md) · bcd8582ad39f |
| Linked docs     | `docs/canonical/architecture/api-integration.md`                                                                                         |
| API contract    | —                                                                                                                                        |
| External status | —                                                                                                                                        |

## 1. What the ticket does

Test "maps its own timeout to REQUEST_TIMEOUT and a caller abort to REQUEST_CANCELED" đôi khi treo tới timeout 10 s của Vitest. Ticket tìm nguyên nhân, cho handler MSW kết thúc khi bị huỷ, thêm timeout chốt chặn cho request bị huỷ, và sửa `backend-client.ts` nếu lỗi nằm ở cách client huỷ.

| Bug                |                                                                                                                                                                                                                |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Environment / role | Vitest node, MSW, Node 24; CI PR #194 (2026-12-02)                                                                                                                                                             |
| Steps to reproduce | Lặp request timeout 20 ms + request huỷ tới handler không bao giờ trả lời                                                                                                                                      |
| Actual → expected  | Request timeout đôi khi không bao giờ kết thúc → luôn `REQUEST_TIMEOUT` trong vài chục ms                                                                                                                      |
| Red command        | Probe 200 vòng: 2/200 treo (phần timeout); ép `gc()` giữa lúc chờ: 40/40 treo                                                                                                                                  |
| Root cause         | Signal mà `new Request(..., { signal })` tạo chỉ được nguồn giữ bằng `WeakRef`; handler không bao giờ xong nên không ai giữ chuỗi request, GC thu gom signal đó và abort không tới fetch. Không do thứ tự huỷ. |
| Regression seam    | `send` trong `backend-client.ts`, test với `fetch` không nghe abort                                                                                                                                            |

Trace to origin:

| Bug line | Origin AC / decision (ticket, version)                                  | Code today                                         | Verdict |
| -------- | ----------------------------------------------------------------------- | -------------------------------------------------- | ------- |
| AC01     | Ticket 58 (bcd8582ad39f): 200 lần liền không lỗi, mỗi lần dưới 1 s      | `send` chỉ chờ `baseFetch`, `backend-client.ts:84` | bug     |
| AC02     | Ticket 58: phân biệt timeout với huỷ, kể cả huỷ trước khi fetch bắt đầu | `noResponseError` đúng; chưa có test huỷ trước     | bug     |
| AC03     | Ticket 58: không tăng timeout của test                                  | `vitest.config.ts` `testTimeout: 10_000`           | bug     |

## 2. AC table

| AC   | Short text (bound to the source wording)                                                       | Owner | Other service does | This project does                                     | Screen / area       | Mockup |
| ---- | ---------------------------------------------------------------------------------------------- | ----- | ------------------ | ----------------------------------------------------- | ------------------- | ------ |
| AC01 | Test chạy lặp 200 lần liên tiếp không thất bại, không quá 1 s mỗi lần.                         | local | —                  | `send` chờ fetch song song với signal của client      | `src/shared/api`    | —      |
| AC02 | Vẫn phân biệt `REQUEST_TIMEOUT` với `REQUEST_CANCELED`, kể cả khi huỷ trước khi fetch bắt đầu. | local | —                  | Giữ mapping theo `reason`; test huỷ trước khi request | `src/shared/api`    | —      |
| AC03 | Không tăng timeout của test để che lỗi.                                                        | local | —                  | Timeout chốt chặn 1 s, thấp hơn 10 s                  | Test backend client | —      |

To code: AC01, AC02, AC03. External: —.

## 3. API

Không đổi API. Hành vi mới của client: request kết thúc ngay khi signal của nó (người gọi hoặc timeout) bị huỷ, kể cả khi fetch bên dưới không nhận được abort.

## 4. Screens / modules

`src/shared/api/backend-client.ts` (`send`), `src/shared/api/backend-client.test.ts`. Không đổi consumer.

## 5. Questions and decisions

| #   | AC   | What is unclear                        | Options                             | Recommendation (bound to the AC)                         | Decision                    | Source                                                   | Long-lived? |
| --- | ---- | -------------------------------------- | ----------------------------------- | -------------------------------------------------------- | --------------------------- | -------------------------------------------------------- | ----------- |
| Q1  | AC01 | Nguyên nhân khác giả thuyết của ticket | Sửa thứ tự huỷ / sửa việc chờ fetch | Sửa việc chờ: probe cho thấy GC, không phải thứ tự       | Race fetch với signal       | Ticket 58 Solution ("tìm thứ tự gây treo trước khi sửa") | no          |
| Q2  | AC01 | Chỉ sửa test hay cả client             | Chỉ test / cả `send`                | Cả `send`: timeout của client phải luôn kết thúc request | Cả `send`                   | Ticket 58 Solution, mục 3                                | no          |
| Q3  | AC01 | Cách lặp 200 lần                       | `--repeat` / script                 | Script: Vitest 4 không có `--repeat`                     | Script 200 lần `vitest run` | Ticket 58 Kiểm tra ("hoặc lặp bằng script")              | no          |
| Q4  | —    | Delivery target                        | review / commit / push / pr         | pr                                                       | pr                          | AGENTS.md: task ready-for-agent được mở PR               | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
