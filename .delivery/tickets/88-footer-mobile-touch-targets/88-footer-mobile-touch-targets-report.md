# 88-footer-mobile-touch-targets: Report — results, evidence, review

|         |                                                                                                                                                                     |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [88-footer-mobile-touch-targets](../../../docs/supporting/plan/tasks/todo/88-footer-mobile-touch-targets/spec.md) — Tăng vùng bấm của link ở Footer trên điện thoại |
| Code    | `feature/88-footer-mobile-touch-targets` — commits: `git log --oneline --grep "88-footer-mobile-touch-targets"`                                                     |
| Date    | 2026-12-25                                                                                                                                                          |
| Mode    | full (slice S1)                                                                                                                                                     |
| Results | unit 2/2 (ticket), 749/749 (`pnpm test`) · e2e 10/10 · real API 0/0                                                                                                 |

## 1. Summary

Cả 7 AC đạt. Dưới 768 px, mỗi link ở Footer có vùng bấm tối thiểu 44 × 44 px (trước đó cao 18 px, hẹp nhất 39 px). Các vùng nằm kề nhau, không chồng, và focus ring bao theo vùng mới. Ở 768 px và 1280 px, ảnh Footer trước và sau giống nhau từng pixel. Review hai trục không có lỗi chặn.

## 2. Results per AC

| AC   | Short text                                 | Tests                                        | Data                               | Result | Evidence                                               |
| ---- | ------------------------------------------ | -------------------------------------------- | ---------------------------------- | ------ | ------------------------------------------------------ |
| AC01 | Link ≥ 44 × 44 px                          | `e2e/home.spec.ts:84` TC-FOOTER-001          | Trang chủ                          | ✅     | `evidence/88-footer-mobile-touch-targets/e2e/AC01/`    |
| AC02 | Không chồng nhau, không cuộn ngang         | `e2e/home.spec.ts:100`, `:103` TC-FOOTER-002 | Trang chủ                          | ✅     | `evidence/88-footer-mobile-touch-targets/e2e/AC02/`    |
| AC03 | Ảnh ở 768 và 1280 px giống nhau            | So pixel: 0 pixel khác ở 4 cặp ảnh           | Trang chủ, ẩn `main` và widget dev | ✅     | `evidence/88-footer-mobile-touch-targets/screenshots/` |
| AC04 | Focus ring đầy đủ khi đi bằng Tab ở 390 px | `e2e/home.spec.ts:116` TC-FOOTER-003         | Trang chủ                          | ✅     | `evidence/88-footer-mobile-touch-targets/e2e/AC04/`    |
| AC05 | E2E mới xanh, `Footer.test.tsx` không sửa  | Bước `e2e` và `tests` của gate               | —                                  | ✅     | `evidence/88-footer-mobile-touch-targets/logs/`        |
| AC06 | Ticket có link trong chỉ mục               | `pnpm docs:check`                            | —                                  | ✅     | `evidence/88-footer-mobile-touch-targets/logs/`        |
| AC07 | Các lệnh kiểm tra xanh                     | Gate, `pnpm test`, `pnpm format:check`       | —                                  | ✅     | `evidence/88-footer-mobile-touch-targets/logs/`        |

Evidence index: `evidence/88-footer-mobile-touch-targets/INDEX.md`. Look first: `evidence/88-footer-mobile-touch-targets/screenshots/after-footer-vi-390-focus.png`.

### Verification

Gate: `.delivery/88-footer-mobile-touch-targets/logs/gate/verify/summary.md` và `.delivery/88-footer-mobile-touch-targets/verification.json`. `pnpm test` (toàn bộ), `pnpm format:check` và `pnpm lint:tooling` (gồm `e2e/`) chạy riêng ngoài gate, đều xanh. Server chạy ở cổng 21000 và 21001, E2E với `CI=true` (1 worker), không test nào phải chạy lại. Trước khi sửa code, TC-FOOTER-001 và TC-FOOTER-003 đỏ; TC-FOOTER-002 xanh sẵn và đỏ khi thử thêm padding trên link inline. E2E chỉ chạy Chromium vì máy không cài Firefox và WebKit.

## 3. External requests

—

## 4. Code review

|                   |                                                                                                                |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| Base              | 6af6139 (HEAD, code chưa commit)                                                                               |
| Diffs             | `logs/review-standards.diff` 263 dòng, `logs/review-spec.diff` 19 dòng                                         |
| Mode              | parallel: hai agent mới, không chung ngữ cảnh với lúc viết code                                                |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/` theo path, `testing/strategy.md`, `traceability.md` |
| Spec inputs       | ticket, spec digest, plan, test index, ảnh; không có userRequested                                             |
| Mechanical checks | check-state, check-test-design, check-ac-trace, check-scope: OK; boundaries GREEN                              |
| Rounds            | 0: không phát hiện nào đổi code; đo thêm và bổ sung report, chạy lại gate `verify`                             |

### 4.1 Standards

| #   | Severity | File:line                     | Finding                                | Standard                             | Verdict                                 |
| --- | -------- | ----------------------------- | -------------------------------------- | ------------------------------------ | --------------------------------------- |
| S1  | medium   | `report.md`                   | Dẫn gate `verify` và INDEX khi chưa có | issue-tracker: chỉ ghi lệnh đã chạy  | fixed: gate nay đã xanh                 |
| S2  | low      | `report.md`                   | Thiếu 320, 375, 414, 1440 px           | ui-accessibility: viewport tối thiểu | fixed: đã đo, ghi vào report            |
| S3  | low      | `e2e/home.spec.ts:107`        | Chỉ chạy Chromium                      | testing: đa trình duyệt              | reported: máy không có trình duyệt khác |
| S4  | low      | `e2e/home.spec.ts:88`         | Một test có hai kết quả                | testing: một test một hành vi        | reported: đều là AC02                   |
| S5  | smell    | `e2e/home.spec.ts:59`, `:118` | Helper khó đọc; kiểm lại chiều cao     | —                                    | reported: chứng minh ring bao vùng mới  |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line             | Finding                            | AC line  | Verdict                               |
| --- | ---------------------------------------------- | --------------------- | ---------------------------------- | -------- | ------------------------------------- |
| P1  | possibly wrong                                 | `report.md`           | Trùng S1                           | AC07     | fixed cùng S1                         |
| P2  | missing                                        | `e2e/home.spec.ts:77` | Thiếu assertion mép trái, căn giữa | Solution | fixed: đo lệch 0 px, `measure.json`   |
| P3  | missing                                        | AC03                  | Script so ảnh ngoài repo           | AC03     | reported: reviewer thấy SHA-256 trùng |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                        | Enough? | Notes                                   |
| ---- | ---------------------------------------------------- | ------- | --------------------------------------- |
| AC01 | TC-FOOTER-001: danh sách link dưới 44 px rỗng        | Có      | —                                       |
| AC02 | TC-FOOTER-002: không cặp chồng, cuộn ngang bằng 0    | Có      | —                                       |
| AC03 | So pixel và SHA-256 của 4 cặp ảnh                    | Có      | Kiểm một lần, không có test hồi quy ảnh |
| AC04 | TC-FOOTER-003: focus, ring 2 px, không bị cắt        | Có      | —                                       |
| AC05 | Gate `e2e`, `tests`; `Footer.test.tsx` không có diff | Có      | —                                       |
| AC06 | `docs:check`                                         | Có      | —                                       |
| AC07 | Các lệnh                                             | Có      | —                                       |

### 4.4 Scope

`check-scope`: SCOPE OK. File dùng chung: `src/shared/components/Footer.tsx`, do AC nói thẳng về Footer; nơi dùng duy nhất là layout shop.

### 4.5 Requested changes

—

### 4.6 Review gaps

Không có gap: S3, S4, S5 và P3 không để AC nào thiếu bằng chứng.

## 5. Risks and open items

| #   | Item                                                                     | Severity | Owner      |
| --- | ------------------------------------------------------------------------ | -------- | ---------- |
| R1  | Có sẵn: header làm trang chủ cuộn ngang 68 px ở 320 px và 13 px ở 375 px | medium   | ticket sau |
| R2  | Có sẵn: trang chủ `en` cuộn ngang 1 px ở 768 px                          | low      | ticket sau |
| R3  | Job CI `production-browser` đang tạm tắt, CI không chạy E2E này          | medium   | ticket 87  |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run src/shared/components/Footer.test.tsx
CI=true pnpm exec playwright test e2e/home.spec.ts --project=chromium
```
