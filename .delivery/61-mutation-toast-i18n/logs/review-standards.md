# Review Standards, vòng 1

Agent mới, đọc `review-standards.diff` (base 228ddb9) và file hiện tại. `pnpm exec eslint` trên các route đã đổi, `render.tsx`, `locale-parity.test.ts`: sạch.

Không có blocker hay major. Hook dùng `useTranslations`, khoá có ở cả vi và en, toast vẫn do `useApiMutation` sở hữu.

## Vi phạm cứng

- S1 (minor): JSDoc tiếng Việt ở `src/testing/render.tsx:54,58` và `src/lang/locale-parity.test.ts:14`. `core/typescript-react.md`: JSDoc viết tiếng Anh, chỉ comment được dùng tiếng Việt.
- S2 (minor): `src/testing/render.tsx:48` dùng `as unknown as Record<TestLocale, AbstractIntlMessages>` cho cả catalog en. `core/typescript-strict-style.md`: không dùng `as unknown as T`. Cast có từ trước, kèm comment, nhưng diff mở rộng nó cho 11 catalog mới.
- S3 (minor): Các hook test tự dựng wrapper và lặp lại cấu hình `QueryClient` (`useSaveAddress.test.tsx:49`, `useUpdateProfile.test.tsx:37`, `useCancelOrder.test.tsx:40`, cùng wrapper sửa trong hai test checkout), trong khi `render.tsx` đã có `createTestQueryClient` và `Providers`. `process/testing.md`: dùng lại helper render; `core/imports-and-reuse.md`: gộp phần trùng nghĩa trong cùng thay đổi. Hai test checkout chỉ đổi wrapper theo AC4.
- S4 (minor): `useCreateOrder.test.tsx:110` gộp hai hành vi trong một `it`. `process/testing.md`: một test một hành vi.
- S5 (minor): Mã `[TC-I18N-00x]` không theo tiền tố `SF-…` của traceability (`strategy.md`); `[TC-…]` là quy ước evidence-map của skill delivery, hai quy ước đang lệch nhau.

## Smell

- S6: Cách kiểm toast không đồng nhất: ba file mock `sonner`, `useCreateOrder.test.tsx` spy `notify`; `toastMock` lặp ở ba file. Nên dùng seam `notify` (`loading-and-toast.md`).
- S7: `checkout.mutations.reservationFailed` dùng cho `useReservation`, mà hook này là query (`useReservation.ts:30`). `data/localization.md`: khoá nói nghĩa.
- S8: `locale-parity.test.ts`: `path.resolve(__dirname)` thừa; vòng `for` thay vì `it.each`.

Verdict: đạt có điều kiện; nên sửa S1–S5, S6–S8 tuỳ chọn.

## Xử lý (vòng 1)

S1, S3, S4, S6, S7, S8: đã sửa. S2: giữ, vì cast có sẵn ở đúng chỗ này và diff không thêm cast mới. S5: giữ, vì `[TC-…]` là khoá evidence-map của flow delivery (ticket 58, 62, 63) và không có dòng `SF-` nào nói về toast mutation.
