# 62-json-ld-search-target: JSON-LD tìm kiếm của site trỏ tới `/search` — Spec

|                 |                                                                                                                      |
| --------------- | -------------------------------------------------------------------------------------------------------------------- |
| Ticket          | [62-json-ld-search-target](../../../docs/supporting/plan/tasks/todo/62-json-ld-search-target/spec.md) · 6bbe2d54028a |
| Linked docs     | `docs/canonical/architecture/README.md`                                                                              |
| API contract    | —                                                                                                                    |
| External status | —                                                                                                                    |

## 1. What the ticket does

`WebSite` JSON-LD của shop layout khai báo `SearchAction` trỏ tới `/{locale}/products?q=`, trang không đọc `q`. Ticket đổi `target` thành `/{locale}/search?q={search_term_string}` và lấy origin từ biến môi trường nếu repo đã có.

| Bug                |                                                                                                  |
| ------------------ | ------------------------------------------------------------------------------------------------ |
| Environment / role | SSR của mọi trang shop, `vi` và `en`; khách đến từ ô tìm kiếm trên kết quả Google                |
| Steps to reproduce | Đọc thẻ `application/ld+json` của trang shop                                                     |
| Actual → expected  | `https://antigravity.store/{locale}/products?q=…` → `<NEXT_PUBLIC_SITE_URL>/{locale}/search?q=…` |
| Red command        | `pnpm exec vitest run "src/app/[locale]/(shop)/layout.test.tsx"`: 2 failed (`target`, `url`)     |
| Root cause         | `src/app/[locale]/(shop)/layout.tsx:19` ghi cứng `/products` và origin `antigravity.store`       |
| Regression seam    | `layout.test.tsx` render layout, đọc JSON-LD; `readSiteOrigin` trong `src/shared/config/env.ts`  |

Trace to origin:

| Bug line | Origin AC / decision (ticket, version)                       | Code today                        | Verdict |
| -------- | ------------------------------------------------------------ | --------------------------------- | ------- |
| AC01     | Ticket 62 (6bbe2d54028a): `target` trỏ `/{locale}/search?q=` | `layout.tsx:19` trỏ `/products`   | bug     |
| AC02     | Ticket 62: test đọc thẻ `application/ld+json`                | chưa có test cho `(shop)/layout`  | bug     |
| AC03     | Ticket 62: `/vi/search?q=` lọc theo từ khoá                  | `useProductSearchListing` đọc `q` | bug     |
| AC04     | Ticket 62: gate lint/typecheck/test/format                   | —                                 | bug     |

## 2. AC table

| AC   | Short text (bound to the source wording)                                            | Owner | Other service does | This project does                      | Screen / area | Mockup |
| ---- | ----------------------------------------------------------------------------------- | ----- | ------------------ | -------------------------------------- | ------------- | ------ |
| AC01 | JSON-LD render ra `.../{locale}/search?q={search_term_string}` cho cả `vi` và `en`. | local | —                  | `target` dùng `/search`, origin từ env | Shop layout   | —      |
| AC02 | Test của `(shop)/layout.tsx` đọc thẻ `application/ld+json` và kiểm `target`.        | local | —                  | `layout.test.tsx` mới                  | Shop layout   | —      |
| AC03 | Mở `/vi/search?q=<từ khoá>` cho kết quả lọc theo từ khoá.                           | local | —                  | Chạy E2E `e2e/search.spec.ts`          | `/search`     | —      |
| AC04 | `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check` xanh.               | local | —                  | Chạy gate                              | Toàn repo     | —      |

To code: AC01, AC02, AC03, AC04. External: —.

## 3. API

Không đổi API. Thêm reader `readSiteOrigin()` trong `src/shared/config/env.ts`.

## 4. Screens / modules

`src/app/[locale]/(shop)/layout.tsx`, `src/shared/config/env.ts`. Không đổi giao diện.

## 5. Questions and decisions

| #   | AC   | What is unclear             | Options                                      | Recommendation (bound to the AC)                 | Decision               | Source                                                 | Long-lived? |
| --- | ---- | --------------------------- | -------------------------------------------- | ------------------------------------------------ | ---------------------- | ------------------------------------------------------ | ----------- |
| Q1  | AC01 | Repo có biến origin chưa    | Có `NEXT_PUBLIC_SITE_URL` / không            | Dùng `NEXT_PUBLIC_SITE_URL`, đã validate         | `NEXT_PUBLIC_SITE_URL` | Ticket 62 Solution; `env.ts:20`                        | no          |
| Q2  | AC01 | Đọc env ở đâu               | `process.env` trong layout / reader `env.ts` | Reader trong `env.ts`, như `readServerApiOrigin` | `readSiteOrigin()`     | `env.ts` header; solid-patterns: env qua module config | no          |
| Q3  | AC01 | Đổi cả `url` của `WebSite`? | Chỉ `target` / cả `url`                      | Cả `url`: cùng origin, tránh hai origin lệch     | Cả hai                 | Ticket 62 Solution ("origin của site")                 | no          |
| Q4  | —    | Delivery target             | review / commit / push / pr                  | pr                                               | pr                     | AGENTS.md: task ready-for-agent được mở PR             | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
