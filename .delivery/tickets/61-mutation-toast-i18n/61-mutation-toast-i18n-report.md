# 61-mutation-toast-i18n: Report — results, evidence, review

|         |                                                                                                                                              |
| ------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [61-mutation-toast-i18n](../../../docs/supporting/plan/tasks/done/61-mutation-toast-i18n/spec.md) — Thông báo kết quả của mutation theo i18n |
| Code    | `fix/61-mutation-toast-i18n` — commits: `git log --oneline --grep "61-mutation-toast-i18n"`                                                  |
| Date    | 2026-12-24                                                                                                                                   |
| Mode    | full (slice S1)                                                                                                                              |
| Results | unit 16/16 (ticket) · repo 718/718 · e2e 0/0 · real API 0/0                                                                                  |

## 1. Summary

Cả 5 AC đạt. Tám hook (address, profile, order, checkout) đọc toast và lỗi qua next-intl (`<ns>.mutations.*`, riêng lỗi giữ chỗ ở `checkout.reservation.failed`); chữ `vi` không đổi, `en` có bản dịch. Mỗi hook có một test toast thành công và một test fallback ở `en`; test parity so mọi namespace hai locale. Hai test checkout cũ chỉ thêm intl provider vào wrapper (quyết định Q2), mọi assertion giữ nguyên.

## 2. Results per AC

| AC   | Short text                                                   | Tests                                                                           | Data                                     | Result | Evidence                                    |
| ---- | ------------------------------------------------------------ | ------------------------------------------------------------------------------- | ---------------------------------------- | ------ | ------------------------------------------- |
| AC01 | Không còn chuỗi tiếng Việt ghi cứng trong 8 hook             | TC-I18N-009 (lỗi giữ chỗ), TC-I18N-010 (thiếu reservation); rà ký tự có dấu     | MSW, auth adapter ném lỗi                | ✅     | `evidence/61-mutation-toast-i18n/e2e/AC01/` |
| AC02 | Khoá mới ở cả `vi` và `en`; test parity                      | `src/lang/locale-parity.test.ts`, TC-I18N-001                                   | `src/lang`                               | ✅     | `evidence/61-mutation-toast-i18n/e2e/AC02/` |
| AC03 | Mỗi namespace ở `en`: toast thành công và fallback tiếng Anh | TC-I18N-002..008, 011..017: cả 8 hook                                           | MSW; response sai schema; lỗi ngoài HTTP | ✅     | `evidence/61-mutation-toast-i18n/e2e/AC03/` |
| AC04 | Test hiện có vẫn xanh, không sửa nội dung                    | 7 test cũ của `useCreateOrder.test.tsx`, `useReservation.test.tsx`              | MSW                                      | ✅     | `evidence/61-mutation-toast-i18n/e2e/AC04/` |
| AC05 | lint, typecheck, test, format:check xanh                     | step:lint, step:typecheck, step:tests; `pnpm test` 737/737; `pnpm format:check` | —                                        | ✅     | `evidence/61-mutation-toast-i18n/logs/`     |

Evidence index: `evidence/61-mutation-toast-i18n/INDEX.md`. Look first: `e2e/AC03/` (toast `en` của cả 8 hook).

### Verification

Gate: `.delivery/61-mutation-toast-i18n/logs/gate/verify/summary.md` (lint, typecheck, tests, boundaries, docs, scope, ac-trace, build: GREEN, chạy lại sau vòng sửa review) và `.delivery/61-mutation-toast-i18n/verification.json`. Ngoài gate: `pnpm test` 111 file, 737 test xanh; `pnpm format:check` xanh. Không có E2E: ticket không đổi flow (plan mục 2). Ngoại lệ AC04 đã duyệt: wrapper của hai test checkout thêm `TestIntlProvider` (spec Q2). Tám test `en` đầu tiên đỏ trước khi sửa hook; tám test thêm ở vòng review (TC-I18N-010..017) viết sau khi hook đã sửa, nên chưa thấy chúng đỏ.

## 3. External requests

—

## 4. Code review

|                   |                                                                                                                |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| Base              | 228ddb9                                                                                                        |
| Diffs             | `logs/review-standards.diff` 716 dòng, `logs/review-spec.diff` 430 dòng                                        |
| Mode              | parallel: hai agent mới, không chung ngữ cảnh với lúc viết code                                                |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/` theo path, `testing/strategy.md`, `traceability.md` |
| Spec inputs       | spec digest, `spec.md` tracker, plan; không có userRequested                                                   |
| Mechanical checks | check-state, check-test-design, check-ac-trace, check-scope: OK                                                |
| Rounds            | 1: sửa S1, S3, S4, S6–S8, P1, P3; gate `review-r1` GREEN, verify GREEN                                         |

### 4.1 Standards

| #   | Severity | Finding                                          | Verdict                                                          |
| --- | -------- | ------------------------------------------------ | ---------------------------------------------------------------- |
| S1  | minor    | JSDoc tiếng Việt trong `render.tsx`, parity test | fixed                                                            |
| S2  | minor    | `as unknown as` cho catalog ở `render.tsx:48`    | kept: cast có sẵn, diff chỉ thêm catalog `en` vào cùng object    |
| S3  | minor    | Hook test tự dựng QueryClient và wrapper         | fixed: `renderHookWithProviders`; test checkout giữ wrapper (Q2) |
| S4  | minor    | TC-I18N-008 gộp hai hành vi                      | fixed: tách thành 008 và 010                                     |
| S5  | minor    | `[TC-…]` lệch quy ước `SF-…`                     | kept: khoá evidence-map của flow delivery, như ticket 58/62/63   |
| S6  | smell    | Mock `sonner` lẫn spy `notify`                   | fixed: spy `notify`                                              |
| S7  | smell    | Lỗi giữ chỗ (query) nằm trong `mutations`        | fixed: `checkout.reservation.failed`                             |
| S8  | smell    | Parity test dùng vòng `for`                      | fixed: `it.each`                                                 |

### 4.2 Spec

| #   | Kind           | Finding                                                 | Verdict                           |
| --- | -------------- | ------------------------------------------------------- | --------------------------------- |
| P1  | missing        | 3 hook và nhánh `updated` không có test                 | fixed: TC-I18N-011..017           |
| P2  | out of scope   | Test checkout: thêm tham số `locale` và `describe` `en` | kept, ghi R3                      |
| P3  | possibly wrong | TC-009 gây fallback khác Q4                             | fixed: Q4 ghi thêm lỗi ngoài HTTP |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome            | Enough? |
| ---- | ---------------------------------------- | ------- |
| AC01 | TC-I18N-009, 010; rà ký tự có dấu 0 dòng | yes     |
| AC02 | TC-I18N-001, mỗi namespace một case      | yes     |
| AC03 | TC-I18N-002..008, 011..017               | yes     |
| AC04 | 7 test cũ của hai file checkout          | yes     |
| AC05 | gate verify, `pnpm format:check`         | yes     |

### 4.4 Scope

`check-scope` xanh (planned 28, shared 0).

### 4.5 Requested changes

Không có.

### 4.6 Review gaps

Không có.

## 5. Risks and open items

| #   | Item                                                                                                                                                              | Severity | Owner           |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | --------------- |
| R1  | Lỗi `ApiError` vẫn hiện message backend (MSW trả tiếng Việt); đổi khi tickets 50–53 dùng API thật                                                                 | low      | tickets 50–53   |
| R2  | `CheckoutErrors` và nhãn pending trong `CheckoutClient.tsx` còn chuỗi tiếng Việt ghi cứng (ngoài phạm vi)                                                         | low      | ticket mới      |
| R3  | Hai test checkout cũ: helper nhận thêm tham số `locale` (mặc định `vi`) và có thêm `describe` `en`, rộng hơn "chỉ đổi wrapper" của Q2; không assertion cũ nào đổi | low      | người review PR |

## 6. Data left on shared environments

| Record | Date | Action | Final state |
| ------ | ---- | ------ | ----------- |
| —      | —    | —      | —           |

## 7. Re-run

```bash
pnpm exec vitest run src/lang/locale-parity.test.ts "src/app/[locale]/(shop)/(protected)/account/_lib/queries" "src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail" "src/app/[locale]/(shop)/(protected)/checkout/_lib/queries"
pnpm lint && pnpm typecheck && pnpm test && pnpm format:check
```
