# 58-flaky-backend-client-abort-test: Plan

Spec: [58-flaky-backend-client-abort-test-spec.md](58-flaky-backend-client-abort-test-spec.md) (decisions and questions: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/done/58-flaky-backend-client-abort-test/plan.md`.

## 0. Slices

| Slice | AC               | Main files                         | Unit / component tests                  | E2E | Depends on |
| ----- | ---------------- | ---------------------------------- | --------------------------------------- | --- | ---------- |
| S1    | AC01, AC02, AC03 | `src/shared/api/backend-client.ts` | `src/shared/api/backend-client.test.ts` | —   | —          |

## 1. Changes per AC

| AC   | Files (new / changed)                                                                                                                                                                                                                                                | Change                                                                                              | Strings / locale keys | Loading / error / empty |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | src/shared/api/backend-client.ts                                                                                                                                                                                                                                     | `send` chờ fetch và đọc body song song với `rejectOnAbort(signal)`, gỡ listener ở `finally`         | —                     | —                       |
| AC02 | src/shared/api/backend-client.test.ts                                                                                                                                                                                                                                | handler `stalledSizes` kết thúc khi bị huỷ; test huỷ trước khi request; test fetch không nghe abort | —                     | —                       |
| AC03 | docs/supporting/plan/tasks/done/58-flaky-backend-client-abort-test/plan.md, docs/supporting/plan/tasks/done/58-flaky-backend-client-abort-test/report.md, docs/supporting/plan/tasks/done/58-flaky-backend-client-abort-test/spec.md, docs/supporting/plan/README.md | timeout chốt chặn 1 s cho request bị huỷ; `testTimeout` giữ 10 s; gate repo                         | —                     | —                       |

Shared files (G1 approves each): `src/shared/api/backend-client.ts` là transport dùng chung của browser và server client; thay đổi chỉ thêm đường kết thúc khi signal huỷ, không đổi mapping lỗi hay request gửi đi.

## 2. Tests per AC

Test design: `.delivery/58-flaky-backend-client-abort-test/test-design.json`.

| AC   | Unit / component (file: case)                                                                                                | E2E (TC: case)                                                         | Visual | Real API |
| ---- | ---------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- | ------ | -------- |
| AC01 | backend-client.test.ts: fetch không nghe abort vẫn kết thúc bằng timeout hoặc huỷ; test timeout/huỷ gốc xanh                 | Chạy tay: script lặp 200 lần `vitest run`, 0 lỗi, test chậm nhất < 1 s | —      | —        |
| AC02 | backend-client.test.ts: signal đã huỷ trước khi request bắt đầu → `REQUEST_CANCELED`; timeout của client → `REQUEST_TIMEOUT` | Chạy tay: probe ép `gc()` 40 vòng, mọi vòng đúng mã                    | —      | —        |
| AC03 | backend-client.test.ts: request bị huỷ có `timeoutMs` 1 s; step:lint, step:typecheck, step:tests                             | Chạy tay: `git diff` không đổi `testTimeout` hay timeout của từng test | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/58-flaky-backend-client-abort-test/evidence-map.json`: ba test của nhóm "failures without a response" → AC01–AC03; `step:lint`, `step:typecheck`, `step:tests` → AC03; lặp 200 lần và probe GC ghi ở report.
