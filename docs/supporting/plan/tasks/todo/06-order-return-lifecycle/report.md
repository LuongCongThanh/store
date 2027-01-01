# Report 06

- **PR:** [#293](https://github.com/LuongCongThanh/store/pull/293)
- **Ngày merge:** —

## Đã làm

- Chi tiết đơn: đơn Đã giao hiện khối "Đổi trả" hướng dẫn liên hệ cửa hàng qua hotline hoặc Zalo trong 7 ngày, ở `vi` và `en`. Không tự tính hạn.
- Bỏ nút "Yêu cầu trả hàng", hook `useRequestReturn`, request, endpoint, MSW handler, hai trạng thái `RETURN_REQUESTED`, `RETURNED` và chữ của chúng.
- Thêm `e2e/orders.spec.ts`; sửa mục Trả hàng của `GLOSSARY.md`, thêm dòng SF-RET-01 vào traceability.

## Lệch so với spec và rủi ro còn lại

- Hướng dẫn nhắc hotline và Zalo nhưng chưa có số và link. Người dùng chọn để sau ngày 2027-01-01; cần một ticket khi có giá trị.
- Có sẵn từ trước, ngoài phạm vi: chi tiết đơn ở `en` còn chữ tiếng Việt viết cứng ("Đơn", "Tổng cộng", "Địa chỉ", "Thanh toán").
- Có sẵn từ trước: `canAdminTransition` và `adminTransitionsFrom` trong `order-transitions.ts` không còn nơi dùng.
- E2E chỉ chạy trên Chromium.

## Test cũ đã chạm

- Xoá `useRequestReturn.test.tsx` và các test của `requestReturn`, `canRequestReturn`, `isWithinReturnWindow`: hành vi bị bỏ theo AC 2.
- `OrderDetailClient.test.tsx`: test nút trả hàng và thông báo quá hạn được thay bằng test hướng dẫn.
- `OrderStatusBadge.test.tsx`, `order-lifecycle.test.tsx`: bỏ hai trạng thái khỏi danh sách.

## Kiểm tra

- `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test`, `pnpm build:ci`.
- E2E `e2e/orders.spec.ts` trên Chromium: 2/2.
- Kết quả gate: `.delivery/06-order-return-lifecycle/logs/gate/verify/summary.md`.

## Acceptance criteria: chạy tay

Khối hướng dẫn hiện đúng ở 390 px và 1280 px, không cuộn ngang ở 390 px.

| Viewport | `vi`                                                                                            | `en`                                                                                            |
| -------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| 390 px   | ![vi](../../../../../../evidence/06-order-return-lifecycle/screenshots/after-order-vi-390.png)  | ![en](../../../../../../evidence/06-order-return-lifecycle/screenshots/after-order-en-390.png)  |
| 1280 px  | ![vi](../../../../../../evidence/06-order-return-lifecycle/screenshots/after-order-vi-1280.png) | ![en](../../../../../../evidence/06-order-return-lifecycle/screenshots/after-order-en-1280.png) |

Bằng chứng: `evidence/06-order-return-lifecycle/INDEX.md`.
