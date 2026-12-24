# 58-flaky-backend-client-abort-test: Report — results, evidence, review

|         |                                                                                                                                                                                      |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Ticket  | [58-flaky-backend-client-abort-test](../../../docs/supporting/plan/tasks/done/58-flaky-backend-client-abort-test/spec.md) — Test timeout và abort của backend client không chập chờn |
| Code    | `fix/58-flaky-backend-client-abort-test` — commits: `git log --oneline --grep "58-flaky-backend-client-abort-test"`                                                                  |
| Date    | 2026-12-23                                                                                                                                                                           |
| Mode    | full (slice S1)                                                                                                                                                                      |
| Results | unit 15/15 (`backend-client.test.ts`) · `pnpm test` xanh · lặp 200 lần: 200/200 lượt, 0 lỗi, chậm nhất 38 ms · real API —                                                            |

## 1. Summary

Test timeout/huỷ của backend client treo vì GC thu gom signal của request đang chờ handler không bao giờ trả lời, không phải vì thứ tự huỷ. `send` giờ chờ fetch song song với signal của chính nó, nên timeout và huỷ luôn kết thúc request. Test dùng handler kết thúc khi bị huỷ, có timeout chốt chặn 1 s, và có thêm ca huỷ trước khi request bắt đầu và ca fetch không nghe abort. Cả 3 AC đạt.

## 2. Results per AC

| AC   | Short text                                                      | Tests                                                                                        | Data | Result | Evidence                   |
| ---- | --------------------------------------------------------------- | -------------------------------------------------------------------------------------------- | ---- | ------ | -------------------------- |
| AC01 | Lặp 200 lần không lỗi, mỗi lần dưới 1 s                         | `backend-client.test.ts` nhóm "failures without a response"; script lặp 200 lần `vitest run` | —    | ✅     | `logs/ac01-repeat.md`      |
| AC02 | Phân biệt `REQUEST_TIMEOUT`/`REQUEST_CANCELED`, kể cả huỷ trước | 2 ca huỷ trước khi request; ca fetch không nghe abort; probe ép `gc()`                       | —    | ✅     | `logs/root-cause-probe.md` |
| AC03 | Không tăng timeout của test                                     | `testTimeout` 10 s không đổi; gate verify                                                    | —    | ✅     | `logs/`                    |

Evidence index: `evidence/58-flaky-backend-client-abort-test/INDEX.md`. Look first: `logs/root-cause-probe.md`, `logs/ac01-repeat.md`.

### Verification

Gate: `.delivery/58-flaky-backend-client-abort-test/logs/gate/verify/summary.md` (lint, typecheck, tests, boundaries, docs, scope, ac-trace, build xanh), `verification.json`. Build chạy với biến môi trường như CI (`NEXT_PUBLIC_API_MOCKING=false`) vì `.env` cục bộ bật MSW.

Assertion: `src/shared/api/backend-client.test.ts` — ca fetch không nghe abort (`REQUEST_TIMEOUT` rồi `REQUEST_CANCELED`, fetch được gọi 2 lần), ca huỷ trước khi request (`REQUEST_CANCELED` với lý do mặc định và lý do chuỗi), test gốc với timeout chốt chặn 1 s.

Trước khi sửa: ca fetch không nghe abort treo tới timeout 10 s của Vitest; probe ép `gc()` 40/40 vòng treo.

## 3. External requests

—

## 4. Code review

Mode `main`: hai lượt Standards rồi Spec trong phiên chính, chung ngữ cảnh với lúc viết code. Chi tiết: `.delivery/58-flaky-backend-client-abort-test/logs/review-standards.md`, `review-spec.md`. Một vòng sửa (chỉ JSDoc), round check `review-r1` xanh.

### 4.1 Standards

| #   | Severity | File:line                             | Finding                                                                 | Standard                                 | Verdict |
| --- | -------- | ------------------------------------- | ----------------------------------------------------------------------- | ---------------------------------------- | ------- |
| 1   | nit      | `src/shared/api/backend-client.ts:45` | JSDoc của `rejectOnAbort` không nói lý do không phải `Error` bị gói lại | solid-patterns: JSDoc nói đúng ngữ nghĩa | fixed   |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line | Finding          | AC line | Verdict |
| --- | ---------------------------------------------- | --------- | ---------------- | ------- | ------- |
| —   | —                                              | —         | Không có finding | —       | —       |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                                                             | Enough? | Notes                                        |
| ---- | ----------------------------------------------------------------------------------------- | ------- | -------------------------------------------- |
| AC01 | `backend-client.test.ts:238`; script lặp 200 lượt (`logs/ac01-repeat.md`)                 | yes     | test fetch không nghe abort đỏ trên code gốc |
| AC02 | `backend-client.test.ts:212`, `:227` (2 ca); probe ép `gc()` (`logs/root-cause-probe.md`) | yes     | —                                            |
| AC03 | `backend-client.test.ts:35` (`GUARD_TIMEOUT_MS`); `vitest.config.ts` không đổi            | yes     | —                                            |

### 4.4 Scope

`check-scope` xanh (planned 2, shared 2: `backend-client.ts` nằm trong `src/shared/`, G1 ghi lý do). Không có file ngoài plan.

### 4.5 Requested changes

| Date | Request | Files | Tests |
| ---- | ------- | ----- | ----- |

## 5. Risks and open items

| #   | Item                                                                                                                               | Severity | Owner      |
| --- | ---------------------------------------------------------------------------------------------------------------------------------- | -------- | ---------- |
| 1   | `abort(reason)` với lý do không phải `Error` nay cho `REQUEST_CANCELED` thay vì `NETWORK_ERROR`; source không gọi `abort` có lý do | low      | maintainer |
| 2   | Fetch thua cuộc đua vẫn chạy tới khi tự nhận abort; không gây unhandled rejection                                                  | info     | —          |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run src/shared/api/backend-client.test.ts
pnpm lint && pnpm typecheck && pnpm test
```
