# 06-order-return-lifecycle: Report — results, evidence, review

|         |                                                                                                                                            |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Ticket  | [06-order-return-lifecycle](../../../docs/supporting/plan/tasks/done/06-order-return-lifecycle/spec.md) — Hướng dẫn đổi trả ở chi tiết đơn |
| Code    | `feature/06-order-return-lifecycle` — commits: `git log --oneline --grep "06-order-return-lifecycle"`                                      |
| Date    | 2027-01-01                                                                                                                                 |
| Mode    | lite                                                                                                                                       |
| Results | unit: gate và `pnpm test` xanh · e2e 2/2 · real API 0/0                                                                                    |

## 1. Summary

Cả hai AC đạt. Đơn Đã giao hiện hướng dẫn liên hệ cửa hàng để đổi trả, đúng `vi` và `en`. Luồng khách tự gửi yêu cầu và hai trạng thái đơn của nó đã bị bỏ. Người dùng để sau số hotline và link Zalo, nên hướng dẫn chỉ nêu kênh liên hệ bằng chữ.

## 2. Results per AC

| AC   | Short text                                   | Tests                            | Data                  | Result | Evidence                                       |
| ---- | -------------------------------------------- | -------------------------------- | --------------------- | ------ | ---------------------------------------------- |
| AC01 | Đơn Đã giao hiện hướng dẫn, đơn khác không   | TC-RET-001, 002, 003, TC-RET-006 | MSW, đơn 1001 và 1002 | ✅     | `evidence/06-order-return-lifecycle/e2e/AC01/` |
| AC02 | Không còn luồng tự gửi và hai trạng thái đơn | TC-RET-004, 005, TC-RET-006      | MSW                   | ✅     | `evidence/06-order-return-lifecycle/e2e/AC02/` |

Evidence index: `evidence/06-order-return-lifecycle/INDEX.md`. Look first: `evidence/06-order-return-lifecycle/screenshots/`.

### Verification

Gate: `.delivery/06-order-return-lifecycle/logs/gate/verify/summary.md` và `.delivery/06-order-return-lifecycle/verification.json`, gồm lint, typecheck, test, E2E, boundaries, docs và build. Ngoài gate: `pnpm test`, `pnpm format:check`. E2E chỉ chạy trên Chromium.

## 3. External requests

Không có.

## 4. Code review

|                   |                                                                                                          |
| ----------------- | -------------------------------------------------------------------------------------------------------- |
| Base              | 7925688                                                                                                  |
| Diffs             | `logs/review-standards.diff` 733 dòng, `logs/review-spec.diff` 425 dòng                                  |
| Mode              | parallel: hai agent mới, không chung ngữ cảnh                                                            |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, rules theo path, `strategy.md`, `traceability.md`, `DESIGN.md` |
| Spec inputs       | `spec.md` tracker, spec digest; không có userRequested                                                   |
| Mechanical checks | check-state, check-test-design, check-ac-trace, check-scope: OK                                          |
| Rounds            | 1: sửa S1, S2, S3, S5, S7, P1, P2, P3; gate `verify` GREEN sau khi sửa                                   |

### 4.1 Standards

| #   | Severity | File:line                         | Finding                                                | Standard               | Verdict                                                      |
| --- | -------- | --------------------------------- | ------------------------------------------------------ | ---------------------- | ------------------------------------------------------------ |
| S1  | hard     | `OrderDetailClient.test.tsx`      | Test không nhắc mã SF-RET-01                           | `strategy.md`, Quy ước | fixed: mã ở `describe` và tiêu đề E2E                        |
| S2  | hard     | `traceability.md:32`              | Dòng thiếu tầng E                                      | `traceability.md`      | fixed                                                        |
| S3  | smell    | `OrderDetailClient.test.tsx`      | Assert "quá hạn" luôn đạt                              | `solid-patterns.md`    | fixed: assert câu chính sách                                 |
| S4  | smell    | `e2e/orders.spec.ts`              | E2E lặp chi tiết của test component                    | `process/testing.md`   | reported: giữ, là bằng chứng trên trình duyệt ở hai ngôn ngữ |
| S5  | smell    | `order-fixtures.ts`               | Đơn `DELIVERED` có `delivered_at: null`                | `process/testing.md`   | fixed                                                        |
| S6  | smell    | `order-transitions.ts`            | Hai hàm chuyển trạng thái của Admin không còn nơi dùng | `solid-patterns.md`    | reported: có từ trước                                        |
| S7  | smell    | `OrderDetailClient.tsx`, fixtures | Ba comment lặp điều kiện huỷ đơn                       | `typescript-react.md`  | fixed: giữ một comment                                       |

### 4.2 Spec

| #   | Kind           | File:line                    | Finding                             | AC line               | Verdict                               |
| --- | -------------- | ---------------------------- | ----------------------------------- | --------------------- | ------------------------------------- |
| P1  | missing        | `OrderDetailClient.test.tsx` | Thiếu ca đơn mới giao               | AC01 "kể từ khi giao" | fixed: fixture đặt ngày giao hiện tại |
| P2  | missing        | `OrderDetailClient.test.tsx` | Đơn giao lâu chỉ kiểm tiêu đề       | AC01 "cùng hướng dẫn" | fixed: kiểm cả câu chính sách         |
| P3  | missing        | `OrderStatusBadge.test.tsx`  | Không kiểm enum trạng thái lúc chạy | AC02 "trạng thái đơn" | fixed: so `OrderStatusSchema.options` |
| P4  | possibly wrong | `traceability.md:32`         | Ghi PASS trước khi chạy gate        | —                     | resolved: gate `verify` xanh          |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome | Enough? | Notes                                                             |
| ---- | ----------------------------- | ------- | ----------------------------------------------------------------- |
| AC01 | TC-RET-001, 002, 003, 006     | yes     | Tiêu đề và câu chính sách ở hai ngôn ngữ; năm trạng thái khác     |
| AC02 | TC-RET-004, 005, 006          | yes     | Endpoint và handler: tìm trong `src`, `e2e` không còn kết quả nào |

### 4.4 Scope

`check-scope` xanh. File dùng chung: `src/shared/api/endpoints.ts` chỉ bỏ `orders.returnRequest`.

### 4.5 Requested changes

Không có.

### 4.6 Review gaps

Không có.

## 5. Risks and open items

| #   | Item                                                              | Severity | Owner      |
| --- | ----------------------------------------------------------------- | -------- | ---------- |
| R1  | Hướng dẫn chưa có số hotline và link Zalo; người dùng chọn để sau | medium   | người dùng |
| R2  | Chi tiết đơn ở `en` còn chữ tiếng Việt viết cứng, có từ trước     | low      | ticket mới |
| R3  | `canAdminTransition`, `adminTransitionsFrom` không còn nơi dùng   | low      | ticket mới |
| R4  | Ticket 53 cũng sửa `orders/_lib`, có thể xung đột                 | low      | ticket 53  |

## 6. Data left on shared environments

| Record | Date | Action | Final state |
| ------ | ---- | ------ | ----------- |
| —      | —    | —      | —           |

## 7. Re-run

```bash
pnpm exec vitest run orders/_lib
pnpm exec playwright test e2e/orders.spec.ts --project=chromium
```
