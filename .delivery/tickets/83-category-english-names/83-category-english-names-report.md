# 83-category-english-names: Report — results, evidence, review

|         |                                                                                                                                      |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Ticket  | [83-category-english-names](../../../docs/supporting/plan/tasks/todo/83-category-english-names/spec.md) — Tên danh mục theo ngôn ngữ |
| Code    | `fix/83-category-english-names` — commits: `git log --oneline --grep "83-category-english-names"`                                    |
| Date    | 2026-12-24                                                                                                                           |
| Mode    | full (slices S1, S2)                                                                                                                 |
| Results | unit 20/20 (ticket) · e2e 7/7 · real API 0/0                                                                                         |

## 1. Summary

Cả 3 AC đạt. Mapper giữ tên Việt trong `name` và chỉ thêm `nameEn` khi có bản dịch; `useCategoryTree` chọn tên theo locale bằng `select`, nên mọi nơi đọc cây (trang danh mục, `CategoryNav`, menu) đổi tên theo locale mà không gọi lại API. Trang danh mục lấy tiêu đề breadcrumb và thông báo không tìm thấy qua next-intl. Review hai trục không có lỗi nặng; vòng 1 sửa 4 điểm nhỏ về test và định dạng.

## 2. Results per AC

| AC   | Short text                                                               | Tests                                                                                                    | Data                                             | Result | Evidence                                       |
| ---- | ------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------ | ------ | ---------------------------------------------- |
| AC01 | `nameEn` ở `en`, fallback `nameVi` khi thiếu; `vi` dùng tên Việt         | `catalog.mapper.test.ts:107` TC-CAT-001; `catalogQuery.test.ts:64` TC-CAT-002, `:72` TC-CAT-003          | Node có và thiếu `nameEn`                        | ✅     | `evidence/83-category-english-names/e2e/AC01/` |
| AC02 | Tiêu đề, cây, breadcrumb, không tìm thấy đúng locale; giữ slug và bộ lọc | `CategoryPageClient.test.tsx:54` TC-CAT-005, `:64` TC-CAT-006, `:71` TC-CAT-007, `:78` TC-CAT-008        | MSW: `khan-quang` có `nameEn`, `that-lung` thiếu | ✅     | `evidence/83-category-english-names/e2e/AC02/` |
| AC03 | HTML server và UI sau hydration ở hai locale; đổi locale trên cache      | `useCategoryTree.test.tsx:19` TC-CAT-004; `e2e/catalog.spec.ts:67` TC-CAT-009 (3 path), `:84` TC-CAT-010 | Fixture E2E `catalog-fixtures.ts`                | ✅     | `evidence/83-category-english-names/e2e/AC03/` |

Evidence index: `evidence/83-category-english-names/INDEX.md`. Look first: `e2e/AC03/tc-cat-010/` (en sau hydration, fallback tiếng Việt, giữ `?gender=women`).

### Verification

Gate: `.delivery/83-category-english-names/logs/gate/verify/summary.md` (lint, typecheck, tests, e2e, boundaries, docs, scope, ac-trace, build: GREEN) và `.delivery/83-category-english-names/verification.json`. E2E ghi bằng chứng với `--workers=1` như CI: với 7 worker dev server biên dịch nguội báo `Unexpected end of JSON input` và test hết giờ. Đã chạy E2E thêm một lần trên bản production build (`ci-env.ts production-browser`): xanh. HTML server chỉ có fallback Suspense nên TC-CAT-009 kiểm HTML không chứa tên của locale kia và hydrate không lỗi (spec Q7). Không có nút đổi ngôn ngữ, nên đổi locale trên cache kiểm ở tầng hook (TC-CAT-004, spec Q6). Mọi test mới đỏ trước khi sửa code; assertion thêm ở vòng review (bộ lọc Gender, fixture `name` khác `nameVi`) viết sau khi code đã đúng, nên chưa thấy chúng đỏ. Gate `review-r1` và `verify` chạy với `CI=1` (1 worker như CI, retry 2): không lần nào dùng retry; chạy không có `CI=1` thì 7 E2E hết giờ vì lỗi biên dịch nguội ở trên.

## 3. External requests

—

## 4. Code review

|                   |                                                                                                                |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| Base              | 228ddb9 (HEAD, code chưa commit)                                                                               |
| Diffs             | `logs/review-standards.diff` 408 dòng, `logs/review-spec.diff` 214 dòng                                        |
| Mode              | parallel: hai agent mới, không chung ngữ cảnh với lúc viết code                                                |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/` theo path, `testing/strategy.md`, `traceability.md` |
| Spec inputs       | spec digest, plan, test index; không có userRequested                                                          |
| Mechanical checks | check-state, check-test-design, check-ac-trace, check-scope: OK; boundaries trong gate GREEN                   |
| Rounds            | 1: sửa S1/P4, S2, P2, P3; gate `review-r1` GREEN, `verify` GREEN                                               |

### 4.1 Standards

| #   | Severity | File:line                          | Finding                                   | Standard                                             | Verdict                                               |
| --- | -------- | ---------------------------------- | ----------------------------------------- | ---------------------------------------------------- | ----------------------------------------------------- |
| S1  | low      | `src/lang/{en,vi}/product.json:26` | `genderOptions` bị format nhiều dòng      | git-workflow: không trộn format vào commit tính năng | fixed: trả về một dòng                                |
| S2  | low      | `useCategoryTree.test.tsx`         | Provider riêng thay `renderWithProviders` | testing.md: dùng helper chung                        | fixed: comment lý do (helper cố định `vi`)            |
| S3  | smell    | `e2e/catalog.spec.ts:84`           | TC-CAT-010 kiểm lại tên đã có ở unit      | testing.md: không test một chi tiết ở mọi tầng       | reported: giữ vì là bằng chứng sau hydration của AC03 |
| S4  | smell    | `catalogQuery.ts:34`               | `locale: string` thay union `Locale`      | strict-style: dùng literal union                     | reported: các hook khác cũng nhận `string`            |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line                          | Finding                                                             | AC line | Verdict                                |
| --- | ---------------------------------------------- | ---------------------------------- | ------------------------------------------------------------------- | ------- | -------------------------------------- |
| P1  | missing                                        | `e2e/catalog.spec.ts:79`           | HTML đầu chỉ có fallback Suspense, chưa chứng minh HTML có tên đúng | AC03    | reported: Q7 đã chấp nhận              |
| P2  | possibly wrong                                 | `catalog.mapper.test.ts:104`       | Fixture `name === nameVi` không bắt lỗi đọc nhầm `name`             | AC01    | fixed: `name` khác `nameVi`            |
| P3  | missing                                        | `e2e/catalog.spec.ts:93`           | Chỉ kiểm URL, không kiểm bộ lọc áp dụng                             | AC02    | fixed: kiểm combobox Gender là "Women" |
| P4  | out of scope                                   | `src/lang/{en,vi}/product.json:26` | Trùng S1                                                            | —       | fixed cùng S1                          |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                                                                      | Enough? | Notes                       |
| ---- | -------------------------------------------------------------------------------------------------- | ------- | --------------------------- |
| AC01 | TC-CAT-001 (`toEqual` cây map), TC-CAT-002, 003 (`tree` và `flat`)                                 | Có      | —                           |
| AC02 | TC-CAT-005..008 (h1, breadcrumb khớp nguyên chuỗi, cây, not-found); TC-CAT-010 (URL, bộ lọc, slug) | Có      | Not-found `vi` giữ chuỗi cũ |
| AC03 | TC-CAT-004 (`isFetching` false, MSW `error`); TC-CAT-009 (3 path); TC-CAT-010                      | Có      | Giới hạn P1                 |

### 4.4 Scope

`check-scope`: SCOPE OK (planned 16, shared 0). Không có file ngoài plan; khối format `genderOptions` đã gỡ.

### 4.5 Requested changes

—

### 4.6 Review gaps

Không có gap: P1 là giới hạn đã chốt ở spec Q7; S3, S4 là smell không chạm AC.

## 5. Risks and open items

| #   | Item                                                                                      | Severity | Owner      |
| --- | ----------------------------------------------------------------------------------------- | -------- | ---------- |
| R1  | `MobileNav` còn chuỗi "Tất cả {name}" viết cứng (spec Q3)                                 | low      | ticket sau |
| R2  | E2E trên máy hết giờ khi nhiều worker và dev server biên dịch nguội; CI chạy 1 worker     | low      | ticket 85  |
| R3  | Job CI `production-browser` đang tạm tắt (ticket 87), nên CI chưa chạy E2E của ticket này | medium   | ticket 87  |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run "src/app/[locale]/(shop)/products/_lib" "src/app/[locale]/(shop)/categories/_lib"
pnpm exec playwright test e2e/catalog.spec.ts --project=chromium --workers=1
```
