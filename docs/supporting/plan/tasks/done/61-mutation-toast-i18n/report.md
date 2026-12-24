# Report 61

- **PR:** [#274](https://github.com/LuongCongThanh/store/pull/274)
- **Ngày merge:** 2026-12-24

## Đã làm

- 8 hook đọc toast và lỗi qua `useTranslations('<ns>.mutations')`:
  - `address`: `useSaveAddress`, `useDeleteAddress`, `useSetDefaultAddress`.
  - `profile`: `useUpdateProfile`.
  - `order`: `useCancelOrder`, `useRequestReturn`.
  - `checkout`: `useCreateOrder` (gồm lỗi thiếu reservation), `useReservation` (lỗi giữ chỗ).
- Khoá `mutations.*` mới (lỗi giữ chỗ ở `checkout.reservation.failed`) ở `src/lang/{vi,en}/{address,profile,order,checkout}.json`; chữ `vi` giữ đúng như trước.
- `src/testing/render.tsx` export `TestIntlProvider` và `renderHookWithProviders(hook, { locale })` (mặc định `vi`); `renderWithProviders` không đổi hành vi.
- Test mới: `src/lang/locale-parity.test.ts` (mọi namespace hai locale cùng tập khoá); test `en` qua hook thật và MSW cho cả 8 hook, mỗi hook một toast thành công và một fallback.

## Lệch so với spec và rủi ro còn lại

- Spec nói namespace `account`; repo không có, nên dùng `address` và `profile` (Solution yêu cầu "namespace sẵn có").
- Lỗi `ApiError` vẫn hiện message backend (MSW hiện trả tiếng Việt); chỉ fallback dùng chuỗi dịch. Tickets 50–53 thay MSW bằng API thật.
- `CheckoutErrors` và nhãn pending trong `CheckoutClient.tsx` còn chuỗi tiếng Việt ghi cứng: ngoài phạm vi.

## Test cũ đã chạm

`allow-test-changes: false`, nhưng `useCreateOrder.test.tsx` và `useReservation.test.tsx` dựng hook không có intl provider, còn `useTranslations` ném lỗi khi thiếu provider. Người dùng chốt ngày 2026-12-24: chỉ thêm `TestIntlProvider` vào wrapper (helper render nhận thêm tham số `locale`, mặc định `vi`), không đổi assertion nào. Hai file này còn có helper nhận thêm tham số `locale` và một `describe` `en` mới.

## Kiểm tra

- Test của ticket xanh; 8 test `en` đầu tiên đỏ trước khi sửa hook, 8 test thêm ở vòng review viết sau khi đã sửa.
- `pnpm lint`, `pnpm typecheck`, `pnpm test` (111 file, 737 test), `pnpm format:check`, `pnpm docs:check`, `pnpm build`: xanh (gate `.delivery/61-mutation-toast-i18n/logs/gate/verify/summary.md`).
- Không có E2E: ticket không đổi flow trình duyệt.

Bằng chứng: `evidence/61-mutation-toast-i18n/INDEX.md`.
