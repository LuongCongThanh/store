# 62-json-ld-search-target: Report — results, evidence, review

|         |                                                                                                                                                     |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [62-json-ld-search-target](../../../docs/supporting/plan/tasks/todo/62-json-ld-search-target/spec.md) — JSON-LD tìm kiếm của site trỏ tới `/search` |
| Code    | `fix/62-json-ld-search-target` — commits: `git log --oneline --grep "62-json-ld-search-target"`                                                     |
| Date    | 2026-12-23                                                                                                                                          |
| Mode    | full (slice S1)                                                                                                                                     |
| Results | unit 23/23 (2 file của ticket) · `pnpm test` xanh · E2E `search.spec.ts` 4/4 (`--workers=1`) · real API —                                           |

## 1. Summary

`WebSite` JSON-LD của shop layout giờ trỏ `SearchAction` tới `/{locale}/search?q={search_term_string}` với origin từ `NEXT_PUBLIC_SITE_URL`. Test layout đọc thẻ JSON-LD cho `vi` và `en`; SSR thật trên dev server cho đúng `target` ở cả hai locale; E2E search xanh. Cả 4 AC đạt. `e2e/search.spec.ts` chập chờn khi dev server biên dịch nguội; A/B cho thấy có sẵn trên `dev`; được ghi riêng.

## 2. Results per AC

| AC   | Short text                                             | Tests                                                                    | Data | Result | Evidence              |
| ---- | ------------------------------------------------------ | ------------------------------------------------------------------------ | ---- | ------ | --------------------- |
| AC01 | JSON-LD `.../{locale}/search?q=` cho `vi` và `en`      | `layout.test.tsx` (2 ca), `env.test.ts` `readSiteOrigin`; SSR dev server | —    | ✅     | `logs/ssr-json-ld.md` |
| AC02 | Test layout đọc `application/ld+json` và kiểm `target` | `layout.test.tsx`                                                        | —    | ✅     | `e2e/AC01-AC02/`      |
| AC03 | `/vi/search?q=` lọc theo từ khoá                       | `e2e/search.spec.ts` (4), `SearchClient.test.tsx` (2)                    | —    | ✅     | `e2e/AC03/`           |
| AC04 | lint, typecheck, test, format:check xanh               | gate verify, `pnpm format:check`                                         | —    | ✅     | `logs/`               |

Evidence index: `evidence/62-json-ld-search-target/INDEX.md`. Look first: `logs/ssr-json-ld.md`, `logs/e2e-search-flake.md`.

### Verification

Gate: `.delivery/62-json-ld-search-target/logs/gate/verify/summary.md` (lint, typecheck, tests, e2e, boundaries, docs, scope, ac-trace, build xanh), `verification.json`. `pnpm format:check` chỉ báo `.claude/settings.local.json` (file cục bộ bị git ignore toàn cục).

Assertion: `src/app/[locale]/(shop)/layout.test.tsx:15` (đúng một thẻ JSON-LD), `:23-30` (`url`, `target`, `query-input` theo locale và origin cấu hình); `src/shared/config/env.test.ts` khối `readSiteOrigin`.

Trước khi sửa: test layout đỏ 2/2 (`target` là `https://antigravity.store/{locale}/products?q=…`).

## 3. External requests

—

## 4. Code review

Mode `main`: hai lượt Standards rồi Spec trong phiên chính, chung ngữ cảnh với lúc viết code. Chi tiết: `.delivery/62-json-ld-search-target/logs/review-standards.md`, `review-spec.md`. Không có finding nên không có vòng sửa.

### 4.1 Standards

| #   | Severity | File:line | Finding          | Standard | Verdict |
| --- | -------- | --------- | ---------------- | -------- | ------- |
| —   | —        | —         | Không có finding | —        | —       |

### 4.2 Spec

| #   | Kind (missing / out of scope / possibly wrong) | File:line | Finding          | AC line | Verdict |
| --- | ---------------------------------------------- | --------- | ---------------- | ------- | ------- |
| —   | —                                              | —         | Không có finding | —       | —       |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                                | Enough? | Notes                                     |
| ---- | ------------------------------------------------------------ | ------- | ----------------------------------------- |
| AC01 | `layout.test.tsx:23-30`; `env.test.ts` `readSiteOrigin`; SSR | yes     | đỏ trước khi sửa                          |
| AC02 | `layout.test.tsx:15`, `:28`                                  | yes     | —                                         |
| AC03 | `e2e/search.spec.ts:16-27`; `SearchClient.test.tsx`          | yes     | E2E chập chờn lúc biên dịch nguội, có sẵn |
| AC04 | gate verify; `pnpm format:check`                             | yes     | —                                         |

### 4.4 Scope

`check-scope` xanh (planned 4, shared 2: `env.ts`, `env.test.ts` nằm trong `src/shared/`, G1 ghi lý do). Không có file ngoài plan.

### 4.5 Requested changes

| Date | Request | Files | Tests |
| ---- | ------- | ----- | ----- |

## 5. Risks and open items

| #   | Item                                                                                                                                                    | Severity | Owner      |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | ---------- |
| 1   | `e2e/search.spec.ts` chập chờn lúc dev server biên dịch nguội (test header search, lỗi JSON khi 4 worker); A/B: có sẵn trên `dev`; đề xuất ticket riêng | medium   | maintainer |
| 2   | Production phải đặt `NEXT_PUBLIC_SITE_URL` đúng origin thật; JSON-LD không còn ghi cứng `antigravity.store`                                             | low      | maintainer |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm exec vitest run "src/app/[locale]/(shop)/layout.test.tsx" src/shared/config/env.test.ts
pnpm exec playwright test e2e/search.spec.ts --project=chromium --workers=1
pnpm lint && pnpm typecheck && pnpm test && pnpm format:check
```
