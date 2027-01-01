# 06-order-return-lifecycle: Hướng dẫn đổi trả ở chi tiết đơn — Spec

|                 |                                                                                                         |
| --------------- | ------------------------------------------------------------------------------------------------------- |
| Ticket          | [06-order-return-lifecycle](../../../docs/supporting/plan/tasks/done/06-order-return-lifecycle/spec.md) |
| Linked docs     | `GLOSSARY.md` mục Trả hàng                                                                              |
| API contract    | `openapi-v0.24.0`: không có endpoint đổi trả cho khách                                                  |
| External status | —                                                                                                       |

## 1. What the ticket does

Bỏ luồng khách tự gửi yêu cầu trả hàng, vốn chỉ chạy trên MSW và trái mô hình be-demo. Đơn Đã giao hiện hướng dẫn liên hệ cửa hàng qua hotline hoặc Zalo, kèm chính sách 7 ngày dưới dạng câu chữ.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                        | Owner | Other service does | This project does                                    | Screen / area | Mockup |
| ---- | ------------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------ | ---------------------------------------------------- | ------------- | ------ |
| AC01 | Đơn Đã giao hiện hướng dẫn liên hệ cửa hàng để đổi trả trong 7 ngày, đúng `vi` và `en`, không tự tính hạn; đơn khác không hiện. | local | —                  | Thêm khối hướng dẫn                                  | Chi tiết đơn  | —      |
| AC02 | Không còn nút gửi yêu cầu, trạng thái `RETURN_REQUESTED`, `RETURNED`, hay endpoint, MSW handler và chữ chỉ phục vụ luồng đó.    | local | —                  | Xoá nút, hook, request, endpoint, handler, khoá dịch | orders, MSW   | —      |

To code: AC01, AC02. External: —.

## 3. API

Bỏ `POST /api/orders/{id}/return-request/`: chỉ có ở MSW, contract của be-demo không có. Không thêm API.

## 4. Screens / modules

Chi tiết đơn. Loading, lỗi và không tìm thấy giữ nguyên. Khối hướng dẫn chỉ hiện khi `status` là `DELIVERED`.

## 5. Questions and decisions

| #   | AC   | What is unclear              | Options                     | Recommendation (bound to the AC) | Decision                                             | Source (doc / user, date / default: rule)        | Long-lived? |
| --- | ---- | ---------------------------- | --------------------------- | -------------------------------- | ---------------------------------------------------- | ------------------------------------------------ | ----------- |
| Q1  | AC01 | Spec cũ trái mô hình be-demo | Theo be-demo / giữ mock     | Theo be-demo                     | Hướng dẫn liên hệ, không tự gửi yêu cầu              | user 2027-01-01                                  | no          |
| Q2  | AC01 | Có tự tính hạn 7 ngày không  | Tính / chỉ nêu chính sách   | Chỉ nêu: API không có ngày giao  | Chỉ nêu chính sách                                   | user 2027-01-01                                  | no          |
| Q3  | AC01 | Số hotline và link Zalo      | Chờ / để sau                | Để sau, không tự đặt giá trị     | Để sau; AC về số và link bấm được ra khỏi ticket này | user 2027-01-01: "cái đó để sau"                 | no          |
| Q4  | —    | Delivery target              | review / commit / push / pr | pr                               | pr                                                   | user 2027-01-01; `AGENTS.md`: quyền Git của task | no          |
| Q5  | AC02 | Test của hành vi bị bỏ       | Xoá / giữ                   | Xoá cùng hành vi                 | Xoá test của `requestReturn` và `useRequestReturn`   | AC02; `phases/respec.md`: removed AC             | no          |

New glossary terms: Đổi trả, Yêu cầu đổi trả (sửa mục Trả hàng; user 2027-01-01 cho phép).

## 6. Plan (lite mode only)

Mode: lite. One slice `S1`. Plan repo: `docs/supporting/plan/tasks/done/06-order-return-lifecycle/plan.md`.

| AC   | Files (new / changed)   | Change                             | Unit / component tests                                                                                     | E2E                               | Visual | Real API |
| ---- | ----------------------- | ---------------------------------- | ---------------------------------------------------------------------------------------------------------- | --------------------------------- | ------ | -------- |
| AC01 | Danh sách AC01 bên dưới | Khối hướng dẫn cho `DELIVERED`     | OrderDetailClient.test.tsx: TC-RET-001 hai ngôn ngữ, TC-RET-002 đơn giao lâu, TC-RET-003 trạng thái khác   | orders.spec.ts: TC-RET-006 vi, en | —      | —        |
| AC02 | Danh sách AC02 bên dưới | Xoá luồng tự gửi và hai trạng thái | OrderDetailClient.test.tsx: TC-RET-004 không còn nút; OrderStatusBadge.test.tsx: TC-RET-005 tập trạng thái | orders.spec.ts: TC-RET-006 vi, en | —      | —        |

Files:

- AC01: src/app/[locale]/(shop)/(protected)/orders/_lib/components/detail/OrderDetailClient.tsx, src/app/[locale]/(shop)/(protected)/orders/_lib/components/detail/OrderDetailClient.test.tsx, src/lang/vi/order.json, src/lang/en/order.json, e2e/orders.spec.ts, GLOSSARY.md, docs/canonical/testing/traceability.md
- AC02: src/app/[locale]/(shop)/(protected)/orders/_lib/api/orders.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/api/order-transitions.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/api/order-transitions.test.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/api/order-lifecycle.test.tsx, src/app/[locale]/(shop)/(protected)/orders/_lib/schemas/order.schema.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/components/shared/OrderStatusBadge.tsx, src/app/[locale]/(shop)/(protected)/orders/_lib/components/shared/OrderStatusBadge.test.tsx, src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useRequestReturn.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useRequestReturn.test.tsx, src/shared/api/endpoints.ts, src/testing/msw/mocks/handlers.ts, src/testing/msw/mocks/order-fixtures.ts
- Docs: docs/supporting/plan/README.md, docs/supporting/plan/tasks/done/06-order-return-lifecycle/spec.md, docs/supporting/plan/tasks/done/06-order-return-lifecycle/plan.md, docs/supporting/plan/tasks/done/06-order-return-lifecycle/report.md

Shared file: `src/shared/api/endpoints.ts` chỉ bỏ `orders.returnRequest`; không còn nơi nào dùng.

Strings / locale keys: thêm `order.returnGuidance.{title,policy}`; bỏ `statusLabels.RETURN_REQUESTED`, `statusLabels.RETURNED`, `mutations.returnRequested`, `mutations.returnRequestFailed`. Loading / error / empty: giữ nguyên. Shared-environment writes: none.

## 7. Source change history

Chưa đổi sau G1. Trước G1, người dùng chốt phạm vi mới và để sau số hotline, link Zalo (Q1–Q3).
