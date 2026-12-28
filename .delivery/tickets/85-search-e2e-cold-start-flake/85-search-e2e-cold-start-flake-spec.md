# 85-search-e2e-cold-start-flake: E2E tìm kiếm ổn định khi dev server biên dịch nguội — Spec

|                 |                                                                                                                                                               |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket          | [85-search-e2e-cold-start-flake](../../../docs/supporting/plan/tasks/done/85-search-e2e-cold-start-flake/spec.md)                                             |
| Linked docs     | [Bằng chứng ở ticket 62](../../../evidence/62-json-ld-search-target/logs/e2e-search-flake.md); [gotcha E2E](../../../docs/supporting/delivery/gotchas/e2e.md) |
| API contract    | —                                                                                                                                                             |
| External status | —                                                                                                                                                             |

## 1. What the ticket does

`e2e/search.spec.ts` đỏ ngẫu nhiên khi `next dev` biên dịch route lần đầu. Ticket tìm nguyên nhân gốc của hai triệu chứng rồi sửa ở hạ tầng E2E. Code app không đổi, người dùng không thấy gì khác.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                      | Owner | Other service does | This project does                   | Screen / area          | Mockup |
| ---- | ----------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------ | ----------------------------------- | ---------------------- | ------ |
| AC01 | Ngay sau `pnpm build`, `playwright test e2e/search.spec.ts --project=chromium --workers=1` xanh 5 lượt liên tiếp, không retry | local | —                  | Biên dịch trước các route của luồng | `e2e/support/`         | —      |
| AC02 | Cùng lệnh với số worker mặc định xanh 5 lượt liên tiếp; log dev server không còn `Unexpected end of JSON input`               | local | —                  | Biên dịch lần lượt, không song song | `e2e/support/`         | —      |
| AC03 | Không tăng timeout của test hay của `expect`, không thêm `waitForTimeout`                                                     | local | —                  | Không đổi thời gian chờ nào         | `playwright.config.ts` | —      |
| AC04 | Report ghi nguyên nhân gốc của hai triệu chứng kèm bằng chứng trước và sau khi sửa                                            | local | —                  | Ghi vào `report.md`                 | tài liệu               | —      |
| AC05 | `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check` xanh                                                          | local | —                  | Gate                                | toàn app               | —      |

To code: AC01–AC05.

## 3. API

| API | New / changed | Request / response change | AC  |
| --- | ------------- | ------------------------- | --- |
| —   | —             | —                         | —   |

New errors to handle: không.

## 4. Screens / modules

- `e2e/support/warm-routes.ts`: `globalSetup` của Playwright, mở `/vi/home`, `/vi/products`, `/vi/search` lần lượt trước test đầu tiên.
- `playwright.config.ts`: khai báo `globalSetup`. Config production và real-backend không đổi.

## 5. Questions and decisions

| #   | AC   | What is unclear                                                    | Options                             | Recommendation (bound to the AC)                    | Decision        | Source                                     | Long-lived? |
| --- | ---- | ------------------------------------------------------------------ | ----------------------------------- | --------------------------------------------------- | --------------- | ------------------------------------------ | ----------- |
| Q1  | AC01 | Ticket đoán Enter tới trước khi header hydrate; log cho thấy không | chờ hydrate / biên dịch trước       | Biên dịch trước: log có `GET /vi/search`, mất 5,7 s | Biên dịch trước | lượt nguội 2026-12-28, 1 worker            | no          |
| Q2  | AC02 | JSON lỗi ở app hay ở Next                                          | sửa app / tránh biên dịch song song | `next-dev-server.js` ghi manifest không khóa        | Tránh song song | mã Next 16.4.6, dòng 601–638               | no          |
| Q3  | AC01 | Mở route nào trước                                                 | route của search / mọi route E2E    | Chỉ ba route spec tìm kiếm dùng                     | Như khuyến nghị | default: phạm vi AC                        | no          |
| Q4  | AC03 | `playwright.config.ts` không nằm trong `e2e/`                      | sửa config / sửa từng spec          | Một dòng config; ticket chỉ giới hạn việc sửa test  | Sửa config      | ticket, mục Solution                       | no          |
| Q5  | —    | Delivery target                                                    | review / commit / push / pr         | pr                                                  | pr              | AGENTS.md: task ready-for-agent được mở PR | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
