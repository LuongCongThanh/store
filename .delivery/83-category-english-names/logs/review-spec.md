# Review Spec — 83-category-english-names

Mode: parallel (agent mới, không chung ngữ cảnh với lúc viết code). Input: spec, plan, `logs/review-spec.diff`, `logs/review-test-titles.txt`, output `check-ac-trace`.

| AC                 | Assertion                                                         | Outcome quan sát                                                                          | Đủ?           |
| ------------------ | ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------- | ------------- |
| AC01               | `catalog.mapper.test.ts:110-115`                                  | `name` tên Việt; `nameEn` chỉ khi có bản dịch (`toEqual`)                                 | Có (P2)       |
| AC01               | `catalogQuery.test.ts:67-69`, `:75`                               | en: "Scarves", thiếu bản dịch về "Phụ kiện", cả `tree` và `flat`; vi giữ tên Việt         | Có            |
| AC02               | `CategoryPageClient.test.tsx:57-61`, `:67-68`, `:74-75`, `:81-82` | h1, breadcrumb khớp đúng chuỗi, cây "Accessories", fallback "Thắt lưng", not-found en, vi | Có            |
| AC02 slug/bộ lọc   | `e2e/catalog.spec.ts:93`, `:96-97`                                | URL giữ `?gender=women`; bấm sang `that-lung`                                             | Yếu (P3)      |
| AC03 cache         | `useCategoryTree.test.tsx:34`, `:39-40`                           | Đổi tên theo locale, `isFetching` false, MSW `error` khi gọi lại                          | Có            |
| AC03 HTML server   | `e2e/catalog.spec.ts:75-81`                                       | HTML không có tên locale kia; h1; không lỗi hydrate                                       | Một phần (P1) |
| AC03 sau hydration | `e2e/catalog.spec.ts:87-91`                                       | h1, breadcrumb, nhánh mở, link "Scarves"                                                  | Có            |

Mọi nơi đọc cây danh mục đi qua `useCategoryTree`, nên `select` áp dụng chung.

| #   | Kind           | File:line                             | Finding                                                                                                                          | AC line  | Đề xuất                   |
| --- | -------------- | ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- | -------- | ------------------------- |
| P1  | missing        | `e2e/catalog.spec.ts:79-80`           | `/en/that-lung` không có tên để kiểm; HTML đầu chỉ có fallback Suspense nên chưa chứng minh HTML chứa tên đúng (Q7 đã chấp nhận) | AC03     | report only               |
| P2  | possibly wrong | `catalog.mapper.test.ts:104`          | Fixture `name === nameVi`: mapper dùng lại `dto.name` vẫn xanh                                                                   | AC01, Q2 | report only / sửa fixture |
| P3  | missing        | `e2e/catalog.spec.ts:93-97`           | Chỉ kiểm query string, không kiểm bộ lọc được áp dụng                                                                            | AC02     | report only               |
| P4  | out of scope   | `src/lang/{en,vi}/product.json:26-31` | Format lại `genderOptions`                                                                                                       | —        | report only / revert      |
