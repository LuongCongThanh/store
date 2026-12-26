# 88-footer-mobile-touch-targets: Tăng vùng bấm của link ở Footer trên điện thoại — Spec

|                 |                                                                                                                   |
| --------------- | ----------------------------------------------------------------------------------------------------------------- |
| Ticket          | [88-footer-mobile-touch-targets](../../../docs/supporting/plan/tasks/done/88-footer-mobile-touch-targets/spec.md) |
| Linked docs     | `DESIGN.md` (mobile ưu tiên target size)                                                                          |
| API contract    | —                                                                                                                 |
| External status | —                                                                                                                 |

## 1. What the ticket does

Trên điện thoại, link ở Footer chỉ cao 18 px và link ngắn nhất rộng 39 px ("Log in"), nên khó bấm. Ticket cho mỗi link vùng bấm tối thiểu 44 × 44 px ở viewport dưới 768 px, chữ giữ nguyên mép trái, các vùng không chồng nhau. Từ 768 px trở lên giao diện giữ nguyên.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                | Owner | Other service does | This project does                   | Screen / area | Mockup |
| ---- | ------------------------------------------------------------------------------------------------------- | ----- | ------------------ | ----------------------------------- | ------------- | ------ |
| AC01 | Ở 390 px và 767 px, cả `vi` và `en`, mọi link trong Footer có bounding box rộng ≥ 44 px và cao ≥ 44 px. | local | —                  | Class `max-md:` trên thẻ `a`        | Footer        | —      |
| AC02 | Ở cùng các viewport đó, không có hai bounding box nào chồng lên nhau và trang không cuộn ngang.         | local | —                  | Khoảng cách dòng dưới `md`          | Footer        | —      |
| AC03 | Ở 768 px và 1280 px, ảnh chụp Footer trước và sau giống nhau; ảnh ghi trong report.                     | local | —                  | Chỉ dùng biến thể `max-md:`; so ảnh | Footer        | —      |
| AC04 | Điều hướng bằng bàn phím ở 390 px: focus ring hiện đầy đủ quanh từng link.                              | local | —                  | Ring nằm trên chính thẻ `a`         | Footer        | —      |
| AC05 | Test E2E mới xanh; `src/shared/components/Footer.test.tsx` xanh mà không sửa.                           | local | —                  | Test mới trong `e2e/home.spec.ts`   | Test          | —      |
| AC06 | Ticket có link trong `docs/supporting/plan/README.md`.                                                  | local | —                  | Thêm dòng 88                        | Docs          | —      |
| AC07 | `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm build` xanh.  | local | —                  | Chạy gate                           | Toàn repo     | —      |

To code: AC01, AC02, AC03, AC04, AC05, AC06, AC07. External: —.

## 3. API

Không đổi.

## 4. Screens / modules

`src/shared/components/Footer.tsx`, dùng chung trong layout shop. Nội dung tĩnh, không có loading, empty hay error.

## 5. Questions and decisions

| #   | AC   | What is unclear                                          | Options                     | Recommendation (bound to the AC)                            | Decision                                            | Source (doc / user, date / default: rule)                                 | Long-lived? |
| --- | ---- | -------------------------------------------------------- | --------------------------- | ----------------------------------------------------------- | --------------------------------------------------- | ------------------------------------------------------------------------- | ----------- |
| Q1  | —    | Status `todo` trong khi agent chỉ nhận `ready-for-agent` | Dừng / nhận                 | Nhận                                                        | Đặt thẳng `in-progress`                             | user 2026-12-25: owner đã duyệt ticket                                    | no          |
| Q2  | —    | Tên branch: spec ghi `fix/88-…`                          | Đổi tên / giữ               | Giữ                                                         | `feature/88-footer-mobile-touch-targets`            | user 2026-12-25: ở lại branch này                                         | no          |
| Q3  | AC01 | Link rộng theo chữ hay theo cột                          | `inline-flex` / `flex`      | `inline-flex`: vùng bấm và ring ôm chữ, tối thiểu 44 px     | `inline-flex`                                       | default: Narrowest style fix                                              | no          |
| Q4  | AC02 | Khoảng cách dòng khi link cao 44 px                      | Giữ 8 px / bỏ               | Bỏ: chữ đã cách nhau 24 px, vùng bấm kề nhau, không chồng   | `max-md:space-y-0`, lề trên danh sách `max-md:mt-1` | Spec ticket, mục Solution: được chỉnh khoảng cách                         | no          |
| Q5  | —    | Delivery target                                          | review / commit / push / pr | pr                                                          | pr                                                  | user 2026-12-25; `AGENTS.md`: quyền Git của task đủ điều kiện             | no          |
| Q6  | AC03 | Hai ảnh của cùng bản code có thể lệch khử răng cưa       | So hash / so pixel          | So pixel, đối chiếu với độ lệch giữa hai lần chụp cùng code | So pixel, ẩn main và widget dev                     | Đo 2026-12-25: phần trên Footer đổi chiều cao khi tải, làm ảnh lệch 28 px | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
