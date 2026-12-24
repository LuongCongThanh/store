# Plan 61: Thông báo kết quả của mutation theo i18n

Branch: `fix/61-mutation-toast-i18n` (từ `dev`). Một PR, không breaking change.

## Phạm vi

- 8 hook đọc chuỗi qua `useTranslations`, khoá `mutations.*` trong namespace sẵn có (không có namespace `account`; dùng `address` và `profile`):
  - `src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/{useSaveAddress,useDeleteAddress,useSetDefaultAddress}.ts` → `address.mutations`.
  - `src/app/[locale]/(shop)/(protected)/account/_lib/queries/profile/useUpdateProfile.ts` → `profile.mutations`.
  - `src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/{useCancelOrder,useRequestReturn}.ts` → `order.mutations`.
  - `src/app/[locale]/(shop)/(protected)/checkout/_lib/queries/{useCreateOrder,useReservation}.ts` → `checkout.mutations` (gồm lỗi "Chưa giữ chỗ" và "Không thể giữ chỗ").
- `src/lang/{vi,en}/{address,profile,order,checkout}.json`: thêm `mutations.*`; chữ `vi` giữ nguyên.
- `src/testing/render.tsx`: export `TestIntlProvider` (locale `vi` mặc định, có catalog `en`) để test hook dựng intl context.
- Không đổi `useApiMutation`, không đổi chuỗi trong component (`CheckoutErrors`, placeholder): ngoài phạm vi.

## Seams kiểm thử

- `src/lang/locale-parity.test.ts`: đọc mọi file JSON của `src/lang/vi` và `src/lang/en`, so tập namespace và tập khoá phẳng.
- Hook thật qua `renderHook` + `TestIntlProvider locale="en"` + `QueryClientProvider`, MSW server thật; mock `sonner` để đọc toast (như `useApiMutation.test.tsx`). Toast fallback: MSW override trả 200 sai schema → ZodError → `errorFallback`.
  - `useSaveAddress.test.tsx` (address), `useUpdateProfile.test.tsx` (profile), `useCancelOrder.test.tsx` (order, đơn `1002` PENDING của user 1).
  - `useCreateOrder.test.tsx` thêm case `en`: đặt đơn thành công; không có reservation → toast fallback và `error.message` tiếng Anh.
  - `useReservation.test.tsx` thêm case `en`: response sai schema → `error` tiếng Anh.
- Hai test checkout hiện có chỉ đổi wrapper sang có `TestIntlProvider`, giữ mọi assertion (quyết định người dùng 2026-12-24).

## Các bước

1. [ ] Thêm `TestIntlProvider` vào `src/testing/render.tsx`; viết `locale-parity.test.ts`.
2. [ ] Viết test `en` cho address, profile, order (đỏ), thêm khoá `vi`/`en`, sửa 6 hook account/orders.
3. [ ] Đổi wrapper 2 test checkout, thêm case `en` (đỏ), thêm khoá `checkout.mutations`, sửa `useCreateOrder`, `useReservation`.
4. [ ] `kind: ui`: chỉ đổi chữ toast, không đổi layout; trạng thái cần xem là toast thành công và lỗi ở cả `vi`, `en` (test ở bước 2–3).
5. [ ] Chạy gate: `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`.

## Rủi ro

- Hook gọi `useTranslations` cần intl provider: mọi màn dùng hook đã nằm dưới `NextIntlClientProvider` của layout locale; test dựng hook phải bọc provider.
- Lỗi `ApiError` vẫn hiện message backend (tiếng Việt từ MSW): ngoài phạm vi ticket.
