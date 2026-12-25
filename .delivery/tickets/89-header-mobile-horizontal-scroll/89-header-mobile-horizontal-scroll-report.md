# 89-header-mobile-horizontal-scroll: Report — results, evidence, review

|         |                                                                                                                                                                               |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [89-header-mobile-horizontal-scroll](../../../docs/supporting/plan/tasks/todo/89-header-mobile-horizontal-scroll/spec.md) — Header không làm trang cuộn ngang trên điện thoại |
| Code    | `feature/89-header-mobile-horizontal-scroll` — commits: `git log --oneline --grep "89-header-mobile-horizontal-scroll"`                                                       |
| Date    | 2026-12-25                                                                                                                                                                    |
| Mode    | full (slice S1)                                                                                                                                                               |
| Results | unit 5/5 (ticket), 842/842 (`pnpm test`) · e2e 19/19 · real API 0/0                                                                                                           |

## 1. Summary

Cả 9 AC đạt. Trang chủ không còn cuộn ngang ở 11 viewport từ 320 đến 1440 px, cả `vi` và `en`, chưa và đã đăng nhập. Ô tìm kiếm mở ở 640–1023 px cũng không làm trang cuộn ngang. Ảnh header ở 390, 1024, 1280 và 1440 px giống hệt trước khi sửa. Hai lỗi có sẵn chưa sửa, xem mục 5.

## 2. Results per AC

| AC   | Short text                            | Tests                                                                 | Data                                | Result | Evidence              |
| ---- | ------------------------------------- | --------------------------------------------------------------------- | ----------------------------------- | ------ | --------------------- |
| AC01 | Không cuộn ngang                      | `e2e/home.spec.ts` TC-HEADER-001, TC-HEADER-002 (`expectHeaderFits`)  | Trang chủ, tài khoản demo           | ✅     | INDEX, `e2e/`         |
| AC02 | Nút nằm trọn, không chồng nhau        | `e2e/home.spec.ts` TC-HEADER-001, TC-HEADER-002 (`misplacedControls`) | Như trên                            | ✅     | INDEX, `e2e/`         |
| AC03 | Nút ≥ 44 × 44 px, tên link logo       | `e2e/home.spec.ts` TC-HEADER-003, TC-HEADER-002 (`expectTouchTarget`) | Như trên                            | ✅     | INDEX, `e2e/`         |
| AC04 | Badge `99+` đầy đủ ở 320 px           | `e2e/home.spec.ts` TC-HEADER-004                                      | 100 sản phẩm trong giỏ và yêu thích | ✅     | INDEX, `e2e/`         |
| AC05 | Ô tìm kiếm mở                         | `e2e/home.spec.ts` TC-HEADER-005                                      | "áo khoác dài"                      | ✅     | INDEX, `e2e/`         |
| AC06 | Ảnh trước và sau giống nhau           | So SHA-256 của 16 cặp ảnh                                             | Ẩn `main` và widget dev             | ✅     | INDEX, `screenshots/` |
| AC07 | E2E xanh, `Header.test.tsx` không sửa | Bước `e2e` và `tests` của gate                                        | —                                   | ✅     | INDEX, `logs/`        |
| AC08 | Link trong chỉ mục                    | `pnpm docs:check`                                                     | —                                   | ✅     | INDEX, `logs/`        |
| AC09 | Các lệnh kiểm tra xanh                | Gate, `pnpm test`, `pnpm format:check`                                | —                                   | ✅     | INDEX, `logs/`        |

Evidence index: `evidence/89-header-mobile-horizontal-scroll/INDEX.md`. Look first: `evidence/89-header-mobile-horizontal-scroll/screenshots/after-badge99-vi-320.png`.

### Verification

Gate: `.delivery/89-header-mobile-horizontal-scroll/logs/gate/verify/summary.md` và `.delivery/89-header-mobile-horizontal-scroll/verification.json`. `pnpm test`, `pnpm format:check` và `pnpm lint:tooling` chạy riêng ngoài gate, đều xanh. Server chạy ở cổng 21010 và 21011, E2E với 1 worker. Trước khi sửa code, cả 9 test mới đỏ. E2E chỉ chạy Chromium vì máy không cài Firefox và WebKit.

## 3. External requests

—

## 4. Code review

|                   |                                                                                                                |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| Base              | cc6d8d6 (HEAD, code chưa commit)                                                                               |
| Diffs             | `logs/review-standards.diff`, `logs/review-spec.diff` (đã cập nhật theo code sau vòng 1)                       |
| Mode              | parallel: hai agent mới, không chung ngữ cảnh với lúc viết code                                                |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/` theo path, `testing/strategy.md`, `traceability.md` |
| Spec inputs       | ticket, spec digest, plan, test index, ảnh; không có userRequested                                             |
| Mechanical checks | check-state, check-test-design, check-ac-trace, check-scope: OK; boundaries GREEN                              |
| Rounds            | 1: thu hẹp badge, bổ sung assertion, đặt tên props; gate `verify` chạy lại xanh                                |

### 4.1 Standards

| #   | Severity | File:line          | Finding                                | Standard                | Verdict                                     |
| --- | -------- | ------------------ | -------------------------------------- | ----------------------- | ------------------------------------------- |
| S1  | low      | `Header.tsx:69`    | Props của `CountBadge` khai báo inline | typescript-strict-style | fixed                                       |
| S2  | low      | `Header.tsx:74`    | Không có test component cho badge      | testing                 | reported: AC07 giữ nguyên `Header.test.tsx` |
| S3  | smell    | `Header.tsx`       | `search.isOpen` lặp ở ba phần tử       | —                       | reported: mỗi chỗ một class                 |
| S4  | low      | `e2e/home.spec.ts` | Phép đo trùng với nhóm test Footer     | code-conventions        | reported: gộp thì phải sửa test cũ          |
| S5  | smell    | `e2e/home.spec.ts` | Tên `boxes` dùng hai nghĩa             | —                       | fixed                                       |
| S6  | low      | `report.md`        | Hai lệnh không có dòng trong gate      | issue-tracker           | fixed: đã chạy lại, xanh                    |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line          | Finding                                | AC line        | Verdict                       |
| --- | ---------------------------------------------- | ------------------ | -------------------------------------- | -------------- | ----------------------------- |
| P1  | out of scope                                   | `Header.tsx:74`    | Badge `99+` đổi ở mọi viewport         | Solution, AC06 | fixed: chỉ dưới 390 px        |
| P2  | missing                                        | `e2e/home.spec.ts` | Chưa đo nút tài khoản khi đã đăng nhập | AC03           | fixed: đo trong TC-HEADER-002 |
| P3  | missing                                        | `e2e/home.spec.ts` | Badge chưa so chiều dọc                | AC04           | fixed                         |
| P4  | missing                                        | `e2e/home.spec.ts` | Nút chưa so chiều dọc với màn hình     | AC02           | fixed                         |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                        | Enough? | Notes                      |
| ---- | ---------------------------------------------------- | ------- | -------------------------- |
| AC01 | Cuộn ngang bằng 0 ở 11 viewport                      | Có      | —                          |
| AC02 | Danh sách nút lệch vị trí rỗng                       | Có      | Đỏ khi thử link logo bị co |
| AC03 | Bounding box ≥ 44 px, tìm link theo tên              | Có      | —                          |
| AC04 | Chữ nằm trong badge, badge trong màn hình            | Có      | —                          |
| AC05 | Chữ đã gõ không bị cắt, đóng được                    | Có      | —                          |
| AC06 | 16 cặp ảnh cùng SHA-256                              | Có      | Kiểm một lần               |
| AC07 | Gate `e2e`, `tests`; `Header.test.tsx` không có diff | Có      | —                          |
| AC08 | `docs:check`                                         | Có      | —                          |
| AC09 | Các lệnh                                             | Có      | —                          |

### 4.4 Scope

`check-scope`: SCOPE OK. File dùng chung: `src/shared/components/Header.tsx`, do AC nói thẳng về header.

### 4.5 Requested changes

—

### 4.6 Review gaps

Không có gap: mọi AC có bằng chứng; S2, S3 và S4 không để AC nào thiếu kiểm tra.

## 5. Risks and open items

| #   | Item                                                            | Severity | Owner      |
| --- | --------------------------------------------------------------- | -------- | ---------- |
| R1  | Có sẵn: `en` ở 1024 px với ô tìm kiếm mở cuộn ngang 17–19 px    | medium   | ticket sau |
| R2  | Có sẵn: badge `99+` bị cắt chữ từ 390 px trở lên                | low      | ticket sau |
| R3  | Job CI `production-browser` đang tạm tắt, CI không chạy E2E này | medium   | ticket 87  |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run src/shared/components/Header.test.tsx
CI=true pnpm exec playwright test e2e/home.spec.ts --project=chromium
```
