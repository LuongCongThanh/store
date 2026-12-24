# 83-category-english-names: Tên danh mục theo ngôn ngữ storefront — Spec

|                 |                                                                                                                                                                |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket          | [83-category-english-names](../../../docs/supporting/plan/tasks/done/83-category-english-names/spec.md) · 7af3431b18ff                                         |
| Linked docs     | [Nghiệm thu 49](../../../docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md) (AC05); `docs/canonical/testing/traceability.md` SF-I18N-01 |
| API contract    | `src/shared/api/generated/openapi.ts` `CategoryTreeNodeDto` (`name`, `nameVi`, `nameEn: string \| null`)                                                       |
| External status | —                                                                                                                                                              |

## 1. What the ticket does

API `GET /categories` trả `nameVi` và `nameEn` (null khi thiếu bản dịch), nhưng `toCategory` chỉ giữ `name`, nên `/en/categories/<slug>` hiện tên Việt. Ticket giữ cả hai tên trong cache, chọn tên theo locale lúc đọc, và chuyển chuỗi cố định của breadcrumb và trạng thái không tìm thấy sang next-intl. Slug, query key và bộ lọc không đổi.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                                        | Owner | Other service does     | This project does                                                        | Screen / area                                | Mockup |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------------- | ----- | ---------------------- | ------------------------------------------------------------------------ | -------------------------------------------- | ------ |
| AC01 | BR-CAT-10. Dùng nameEn ở en khi có bản dịch và fallback nameVi khi thiếu. Trang vi dùng tên Việt.                                               | local | Trả `nameVi`, `nameEn` | Mapper giữ hai tên; `useCategoryTree` chọn tên theo locale               | Mọi nơi đọc cây danh mục                     | —      |
| AC02 | Tiêu đề, cây, breadcrumb và thông báo không tìm thấy đúng locale. Giữ nguyên slug và bộ lọc.                                                    | local | —                      | Chuỗi cố định của trang danh mục qua next-intl; tên từ AC01              | `/[locale]/categories/[slug]`, `CategoryNav` | —      |
| AC03 | Kiểm tra HTML server và giao diện sau hydration ở cả hai locale với danh mục có và thiếu bản dịch. Kiểm tra đổi locale khi cache đã có dữ liệu. | local | —                      | E2E đọc HTML server và UI sau hydration; test hook đổi locale trên cache | `/vi`, `/en` categories                      | —      |

To code: AC01, AC02, AC03. External: —.

## 3. API

Không đổi request. Response đã có `nameVi`, `nameEn`; storefront bắt đầu đọc hai trường này (trước đây chỉ `name`).

## 4. Screens / modules

- `products/_lib/api/catalog.api.ts` (`CategoryNode`), `catalog.mapper.ts` (`toCategory`).
- `products/_lib/queries/useCategoryTree.ts`, `catalogQuery.ts`: chọn tên theo locale bằng `select`, cache giữ nguyên dữ liệu hai ngôn ngữ.
- `categories/_lib/components/CategoryPageClient.tsx`: breadcrumb và trạng thái không tìm thấy.
- Người đọc cây hưởng AC01 không cần sửa: `CategoryNav`, `DesktopMegaMenu`, `MobileNav`, `SectionReadyToWear`.
- E2E: `e2e/support/catalog-fixtures.ts` (thêm một danh mục có và một danh mục thiếu bản dịch), `e2e/catalog.spec.ts`.

## 5. Questions and decisions

| #   | AC   | What is unclear                         | Options                                                 | Recommendation (bound to the AC)                                                   | Decision                                               | Source                                                                                             | Long-lived? |
| --- | ---- | --------------------------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------------------- | ------------------------------------------------------ | -------------------------------------------------------------------------------------------------- | ----------- |
| Q1  | AC01 | Chọn tên ở đâu                          | Mapper theo locale / mỗi component / `select` của query | `select` theo locale: cache không có locale, đổi locale không refetch              | `select` trong `useCategoryTree`                       | default: AC03 "đổi locale khi cache đã có dữ liệu"; key `catalogKeys.categories()` không có locale | no          |
| Q2  | AC01 | Kiểu của bản dịch trong `CategoryNode`  | `nameEn: string \| null` bắt buộc / `nameEn?: string`   | `nameEn?: string`: thiếu trường là thiếu bản dịch                                  | `nameEn?: string`; `name` là tên Việt (`nameVi`)       | default: ticket `allow-test-changes: false`, 8 file test dựng `CategoryNode` không có `nameEn`     | no          |
| Q3  | AC02 | Phạm vi chuỗi cố định                   | Chỉ trang danh mục / thêm `MobileNav` "Tất cả {name}"   | Trang danh mục (tiêu đề, breadcrumb, không tìm thấy)                               | Trang danh mục; `MobileNav` ghi vào rủi ro             | default: AC02 liệt kê tiêu đề, cây, breadcrumb, thông báo không tìm thấy                           | no          |
| Q4  | AC03 | Dữ liệu E2E có và thiếu bản dịch        | Sửa danh mục cũ / thêm danh mục mới                     | Thêm hai danh mục con dưới `accessories`                                           | Thêm `khan-quang` (có `nameEn`) và `that-lung` (thiếu) | default: test cũ khẳng định tên danh mục hiện có                                                   | no          |
| Q5  | —    | Delivery target                         | review / commit / push / pr                             | pr                                                                                 | pr                                                     | AGENTS.md: task `ready-for-agent` được mở PR                                                       | no          |
| Q6  | AC03 | Đổi locale khi chưa có nút đổi ngôn ngữ | E2E bấm đổi / hai URL + test hook                       | Hai URL locale; đổi locale ở TC-CAT-004                                            | Như khuyến nghị                                        | `src/` không có language switcher                                                                  | no          |
| Q7  | AC03 | HTML server có tên đúng locale          | Tìm `<h1>` / HTML không có tên locale kia               | HTML đầu chỉ có fallback Suspense: kiểm không có tên locale kia, hydrate không lỗi | Như khuyến nghị                                        | E2E 2026-12-24                                                                                     | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
