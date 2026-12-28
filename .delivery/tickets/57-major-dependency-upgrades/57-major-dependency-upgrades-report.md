# 57-major-dependency-upgrades: Report — results, evidence, review

|         |                                                                                                                                           |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [57-major-dependency-upgrades](../../../docs/supporting/plan/tasks/todo/57-major-dependency-upgrades/spec.md) — Nâng các dependency major |
| Code    | `feature/57-major-dependency-upgrades` — commits: `git log --oneline --grep "57-major-dependency-upgrades"`                               |
| Date    | 2026-12-28                                                                                                                                |
| Mode    | full (slices S1, S2, S3)                                                                                                                  |
| Results | unit 1650/1651 (1 đỏ đã chấp nhận, Q3) · e2e 2/2 · real API — (capability off)                                                            |

## 1. Summary

Bốn GitHub Action, Vitest 5.1.2 và `@hookform/resolvers` 7.0.9 đã vào repo. Vitest 5 cho đúng kết quả từng file và đúng số coverage của bản 4.1.12. Bảy form dùng `zodResolver` có test lỗi validation, xanh trên cả resolvers 5 và 7. AC01 còn chờ CI của PR. Việc tải artifact Playwright được kiểm ở ticket 87 theo quyết định của người dùng (Q2).

## 2. Results per AC

| AC   | Short text                      | Tests                                | Data                          | Result                             | Evidence                                         |
| ---- | ------------------------------- | ------------------------------------ | ----------------------------- | ---------------------------------- | ------------------------------------------------ |
| AC01 | Bốn action đúng major; CI xanh  | TC-DEP-001                           | 35 dòng `uses:` ở ba workflow | ✅ phần version; CI chạy khi mở PR | `evidence/57-major-dependency-upgrades/INDEX.md` |
| AC02 | Vitest 5, cùng kết quả          | TC-DEP-002                           | 1651 test, 33 file coverage   | ✅                                 | `evidence/57-major-dependency-upgrades/INDEX.md` |
| AC03 | Resolvers 7, lỗi form như trước | TC-FORM-001..008; E2E auth, checkout | MSW                           | ✅                                 | `evidence/57-major-dependency-upgrades/INDEX.md` |
| AC04 | Dependabot không mở PR major    | TC-DEP-003                           | `.github/dependabot.yml`      | ✅                                 | `evidence/57-major-dependency-upgrades/INDEX.md` |

Evidence index: `evidence/57-major-dependency-upgrades/INDEX.md`. Look first: TC-DEP-002 và TC-FORM-001..008 trong bảng đó.

### Verification

- Gate `verify`: mọi bước GREEN, gồm `build:ci`; `.delivery/57-major-dependency-upgrades/verification.json`. Test Q3 được loại qua `testExclude` (Q9).
- `pnpm test:tooling` chạy riêng: chỉ `scripts/agent-run/checkout.test.ts` đỏ, đỏ cả trên commit gốc. Chạy qua `full-check` thì `exec.test.ts` cũng đỏ: công cụ đó để lại zombie. `pnpm lint:tooling` và `pnpm format:check` xanh.
- TC-DEP-002 so từng file: số test xanh và đỏ, bốn chỉ số coverage. 13 tiêu đề test khác cách in tham số (bỏ dấu nháy, giới hạn độ dài), đúng như migration guide.
- Bỏ `zodResolver` khỏi bảy form: 8/8 TC-FORM đỏ.
- E2E lần đầu đỏ 2/2 vì dev server biên dịch nguội (`/vi/home` 8,5 s, assertion chờ 5 s); sau khi mở trước các route thì xanh 2/2 lượt.

## 3. External requests

Không có.

## 4. Code review

|                   |                                                                                                                        |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Base              | `5b51b88` (`HEAD`, chưa commit)                                                                                        |
| Diffs             | `review-standards.diff`, `review-spec.diff` trong `.delivery/57-major-dependency-upgrades/logs/`                       |
| Mode              | main: hai lượt riêng trong phiên chính, Standards trước; chung ngữ cảnh với người viết code                            |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/process/testing.md`, `testing/strategy.md`, `traceability.md` |
| Spec inputs       | spec, plan, ticket gốc, câu trả lời Q1–Q3; `userRequested` rỗng                                                        |
| Mechanical checks | check-state, check-test-design, check-ac-trace, check-scope OK; boundaries GREEN                                       |
| Rounds            | 1: sửa S1 và S2 trước gate verify; gate verify GREEN sau khi sửa                                                       |

### 4.1 Standards

| #   | Severity   | File:line                                                                                   | Finding                              | Standard                               | Verdict          |
| --- | ---------- | ------------------------------------------------------------------------------------------- | ------------------------------------ | -------------------------------------- | ---------------- |
| S1  | should-fix | `src/app/[locale]/(auth)/_lib/components/login/LoginForm.test.tsx:14` và sáu file cùng loại | Gọi thẳng `userEvent.click`          | `testing.md`: dùng `userEvent.setup()` | fixed            |
| S2  | should-fix | `CheckoutScreen.test.tsx:45`                                                                | Không trả store giỏ về rỗng sau test | `testing.md`: reset store sau mỗi test | fixed            |
| S3  | nit        | `.agents/skills/vitest/SKILL.md:8`                                                          | Skill còn ghi "Vitest 4.x"           | —                                      | reported: Q8, R2 |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line                      | Finding                                   | AC line | Verdict                                  |
| --- | ---------------------------------------------- | ------------------------------ | ----------------------------------------- | ------- | ---------------------------------------- |
| P1  | missing                                        | `.github/workflows/ci.yml:189` | `upload-artifact@v7` chưa chạy vì job tắt | AC01    | reported: Q2, ticket 87                  |
| P2  | out of scope                                   | `delivery.config.json:23`      | Thêm `testExclude`, không AC nào nêu      | AC02    | reported: Q9, chỉ loại test đã chấp nhận |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                                | Enough? | Notes                                                    |
| ---- | ------------------------------------------------------------ | ------- | -------------------------------------------------------- |
| AC01 | TC-DEP-001                                                   | yes     | CI của PR chạy thật ba action; `upload-artifact` theo Q2 |
| AC02 | TC-DEP-002                                                   | yes     | so theo file, không chỉ tổng                             |
| AC03 | TC-FORM-001..008; `e2e/auth.spec.ts`, `e2e/checkout.spec.ts` | yes     | đọc câu lỗi ở từng field, action không được gọi          |
| AC04 | TC-DEP-003                                                   | yes     | file giống `dev`, hai ecosystem bỏ qua major             |

### 4.4 Scope

`check-scope` OK. File dùng chung: `src/testing/setup.ts` đổi một import; mọi test chạy lại. Không file ngoài plan.

### 4.5 Requested changes

| Date | Request  | Files | Tests |
| ---- | -------- | ----- | ----- |
| —    | Không có | —     | —     |

### 4.6 Review gaps

| #   | Gap                                      | Touches (AC id / behavior / safety / none; keep these words) | Recommendation                   | Decision (user, date: answer; "not asked: reason" only for none) |
| --- | ---------------------------------------- | ------------------------------------------------------------ | -------------------------------- | ---------------------------------------------------------------- |
| G1  | `upload-artifact@v7` chưa chạy trên CI   | AC01                                                         | Kiểm khi bật lại job ở ticket 87 | user, 2026-12-28: đổi v7, giữ job tắt, kiểm ở ticket 87          |
| G2  | `checkout.test.ts` đỏ ở máy chạy tự động | AC02                                                         | Lấy CI làm chuẩn                 | user, 2026-12-28: chấp nhận riêng test này                       |

## 5. Risks and open items

| #   | Item                                                                                                                                          | Severity | Owner                        |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------- | -------- | ---------------------------- |
| R1  | `contract-bump.yml` và `publish-image.yml` chỉ chạy sau khi merge vào `dev`, PR không kiểm được                                               | medium   | người merge xem lần chạy đầu |
| R2  | Skill `vitest` còn ghi Vitest 4.x và khuyên không dùng API bản 5                                                                              | low      | ticket nhỏ sau PR này        |
| R3  | Có từ trước: checkout, field chưa chạm hiện lỗi tiếng Anh "Invalid input: expected string, received undefined" vì form thiếu giá trị mặc định | medium   | ticket riêng                 |
| R4  | Có từ trước: form đăng nhập gắn `aria-invalid` và mô tả lỗi vào thẻ bọc, không vào ô nhập                                                     | medium   | ticket riêng                 |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run $(grep -rl "TC-FORM-" src)
pnpm test && pnpm test:coverage
pnpm build:ci
```
