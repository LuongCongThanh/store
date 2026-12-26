# 89-header-mobile-horizontal-scroll: Header không làm trang cuộn ngang trên điện thoại — Spec

|                 |                                                                                                                           |
| --------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Ticket          | [89-header-mobile-horizontal-scroll](../../../docs/supporting/plan/tasks/done/89-header-mobile-horizontal-scroll/spec.md) |
| Linked docs     | [report 88](../../../docs/supporting/plan/tasks/done/88-footer-mobile-touch-targets/report.md), `DESIGN.md`               |
| API contract    | —                                                                                                                         |
| External status | —                                                                                                                         |

## 1. What the ticket does

Header rộng hơn màn hình điện thoại nên trang chủ cuộn ngang 68 px ở 320 px và 13 px ở 375 px. Trang `en` cũng cuộn ngang ở 768 px, và ô tìm kiếm đang mở làm trang cuộn ngang ở 640–1023 px. Ticket làm header vừa màn hình ở mọi viewport, giữ đủ nút 44 px và giữ giao diện từ 390 đến dưới 640 px và từ 1024 px.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                            | Owner | Other service does | This project does                                          | Screen / area | Mockup |
| ---- | ------------------------------------------------------------------------------------------------------------------- | ----- | ------------------ | ---------------------------------------------------------- | ------------- | ------ |
| AC01 | Trang chủ `vi` và `en` không cuộn ngang ở 11 viewport từ 320 đến 1440 px, chưa và đã đăng nhập.                     | local | —                  | Ẩn chữ logo dưới 390 px; hàng điều hướng gọn hơn dưới `lg` | Header        | —      |
| AC02 | Ở cùng viewport và trạng thái đó, mọi nút trong header nằm trọn trong màn hình, không chồng nhau hay lên link logo. | local | —                  | Như AC01                                                   | Header        | —      |
| AC03 | Ở 320 và 375 px, bốn nút từ 44 × 44 px; link logo có tên chứa "ANTIGRAVITY".                                        | local | —                  | `sr-only` thay vì `hidden`                                 | Header        | —      |
| AC04 | Badge `99+` của giỏ hàng và yêu thích ở 320 px hiện đầy đủ, trang không cuộn ngang.                                 | local | —                  | Badge giãn theo chữ `99+`                                  | Header        | —      |
| AC05 | Mở ô tìm kiếm ở 640, 767, 768 và 1023 px: trang không cuộn ngang, ô nhập và nút đóng dùng được.                     | local | —                  | Ô nhập co lại được, chữ logo nhường chỗ                    | Header        | —      |
| AC06 | Ở 390, 1024, 1280 và 1440 px, ảnh header trước và sau giống nhau; ảnh ghi trong report.                             | local | —                  | So ảnh                                                     | Header        | —      |
| AC07 | Test E2E mới xanh; `Header.test.tsx` xanh mà không sửa.                                                             | local | —                  | Test trong `e2e/home.spec.ts`                              | Test          | —      |
| AC08 | Ticket có link trong `docs/supporting/plan/README.md`.                                                              | local | —                  | Thêm dòng 89                                               | Docs          | —      |
| AC09 | `pnpm lint`, `typecheck`, `test`, `format:check`, `docs:check`, `build` xanh.                                       | local | —                  | Chạy gate                                                  | Toàn repo     | —      |

To code: AC01, AC02, AC03, AC04, AC05, AC06, AC07, AC08, AC09. External: —.

## 3. API

Không đổi.

## 4. Screens / modules

`src/shared/components/Header.tsx`, dùng trong layout shop. Trạng thái: chưa đăng nhập, đã đăng nhập, ô tìm kiếm mở, có badge.

## 5. Questions and decisions

| #   | AC   | What is unclear                                   | Options                        | Recommendation (bound to the AC)              | Decision                                     | Source (doc / user, date / default: rule)                     | Long-lived? |
| --- | ---- | ------------------------------------------------- | ------------------------------ | --------------------------------------------- | -------------------------------------------- | ------------------------------------------------------------- | ----------- |
| Q1  | —    | Status `todo`, agent chỉ nhận `ready-for-agent`   | Dừng / nhận                    | Nhận                                          | Đặt thẳng `in-progress`                      | user 2026-12-25: owner đã duyệt ticket                        | no          |
| Q2  | —    | Spec ghi branch `fix/89-…`                        | Đổi tên / giữ                  | Giữ                                           | `feature/89-header-mobile-horizontal-scroll` | user 2026-12-25: ở lại branch này                             | no          |
| Q3  | —    | Delivery target                                   | review / commit / push / pr    | pr                                            | pr                                           | user 2026-12-25; `AGENTS.md`: quyền Git của task đủ điều kiện | no          |
| Q4  | AC01 | Nguyên nhân cuộn 1 px ở 768 px (`en`)             | —                              | —                                             | Hàng cần tối thiểu 745 px, chỉ có 720 px     | Đo 2026-12-25 trên code cũ                                    | no          |
| Q5  | AC01 | Lấy 25 px ở 768 px từ đâu                         | Ẩn ".STORE" / giảm khoảng cách | Giảm: không mất nội dung                      | Dưới `lg`: khoảng cách 16 px, link `px-2`    | default: Narrowest style fix                                  | no          |
| Q6  | AC05 | Chỉ co ô nhập là đủ?                              | Chỉ co / thêm ẩn chữ logo      | Ẩn: ở 768 px (`en`) chỉ co thì ô nhập hết chỗ | Ẩn chữ logo khi ô tìm kiếm mở, dưới `lg`     | Đo 2026-12-25                                                 | no          |
| Q7  | AC05 | Ở 1024 px (`en`) ô tìm kiếm mở cũng tràn 17–19 px | Sửa / giữ                      | Giữ, ghi vào report                           | Không đổi từ 1024 px                         | Spec ticket: từ 1024 px giữ nguyên giao diện                  | no          |
| Q8  | AC04 | Badge `99+` bị cắt chữ ở mọi viewport             | Chỉ dưới 390 px / mọi viewport | Dưới 390 px, phần còn lại ghi vào report      | Chỉ sửa dưới 390 px                          | Spec ticket: 390–639 px và từ 1024 px giữ nguyên giao diện    | no          |
| Q9  | AC03 | Dưới 390 px link logo chỉ còn 36 × 36 px          | Giữ / tối thiểu 44 px          | 44 px                                         | `min-h-11 min-w-11` trên link                | `DESIGN.md`: mobile ưu tiên target size                       | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
