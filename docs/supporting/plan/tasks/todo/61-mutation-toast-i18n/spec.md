---
status: ready-for-agent
blocked-by:
  - 59-shop-route-structure
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 61: Thông báo kết quả của mutation theo i18n

Branch: `fix/61-mutation-toast-i18n`

Work Item: `P0-FND-SF-I18N` trong Phase 0 (workspace `docs/business-implementation/phases/phase-0.md`).

## Problem Statement

Các hook gọi `useApiMutation` truyền `successMessage` và `errorFallback` bằng chuỗi tiếng Việt ghi cứng, nên người dùng `en` nhận toast tiếng Việt. Ví dụ `useCancelOrder`: `'Đã huỷ đơn hàng'`, `'Huỷ đơn hàng thất bại. Vui lòng thử lại.'`. Bảy hook bị ảnh hưởng (đường dẫn theo cấu trúc sau Ticket 59):

- `(protected)/account/_lib/queries/addresses/{useSaveAddress,useDeleteAddress,useSetDefaultAddress}.ts`
- `(protected)/account/_lib/queries/profile/useUpdateProfile.ts`
- `(protected)/orders/_lib/queries/detail/{useCancelOrder,useRequestReturn}.ts`
- `(protected)/checkout/_lib/queries/useCreateOrder.ts` (cả lỗi "Chưa giữ chỗ sản phẩm…")

`useReservation` cũng trả chuỗi lỗi tiếng Việt ghi cứng ("Không thể giữ chỗ sản phẩm…").

## Solution

Lấy các chuỗi này qua `useTranslations` trong từng hook, với khoá trong namespace sẵn có (`account`, `order`, `checkout`) cho cả `vi` và `en`. Chữ `vi` giữ đúng như hiện tại. Không đổi `useApiMutation`.

## Acceptance criteria

- [ ] Không còn chuỗi tiếng Việt ghi cứng trong `successMessage`, `errorFallback` hoặc chuỗi lỗi trả cho người dùng của 8 hook trên.
- [ ] Mỗi khoá mới có ở cả `src/lang/vi` và `src/lang/en`; test đối chiếu tập khoá hai locale khớp nhau.
- [ ] Test qua interface thật cho ít nhất một mutation mỗi namespace ở locale `en`: toast thành công và toast lỗi fallback hiện chữ tiếng Anh.
- [ ] Test hiện có vẫn xanh, không sửa nội dung test.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check` xanh.

## Ghi chú/rủi ro

- Ngoài phạm vi: nhãn trạng thái đơn (Ticket 04), các chuỗi cứng khác trong component. Toàn repo còn khoảng 92 file chứa ký tự tiếng Việt ngoài `src/lang` (gồm cả comment và mock), cần một lượt kiểm kê riêng nếu muốn dọn hết.
