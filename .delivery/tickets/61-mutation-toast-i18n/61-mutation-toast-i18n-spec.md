# 61-mutation-toast-i18n: Thông báo kết quả của mutation theo i18n — Spec

|                 |                                                                                                                  |
| --------------- | ---------------------------------------------------------------------------------------------------------------- |
| Ticket          | [61-mutation-toast-i18n](../../../docs/supporting/plan/tasks/todo/61-mutation-toast-i18n/spec.md) · 82794ea0bd30 |
| Linked docs     | `.claude/rules/data/localization.md`                                                                             |
| API contract    | —                                                                                                                |
| External status | —                                                                                                                |

## 1. What the ticket does

Tám hook mutation/reservation của account, orders và checkout truyền chuỗi tiếng Việt ghi cứng cho toast và lỗi, nên Khách hàng `en` đọc tiếng Việt. Ticket lấy các chuỗi qua `useTranslations` trong từng hook, với khoá mới ở namespace sẵn có cho cả `vi` và `en`; chữ `vi` giữ nguyên. `useApiMutation` không đổi.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                        | Owner | Other service does | This project does                                        | Screen / area                     | Mockup |
| ---- | ------------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------ | -------------------------------------------------------- | --------------------------------- | ------ |
| AC01 | Không còn chuỗi tiếng Việt ghi cứng trong `successMessage`, `errorFallback` hoặc chuỗi lỗi trả cho người dùng của 8 hook trên.  | local | —                  | 8 hook đọc chuỗi qua `useTranslations`                   | account, orders, checkout         | —      |
| AC02 | Mỗi khoá mới có ở cả `src/lang/vi` và `src/lang/en`; test đối chiếu tập khoá hai locale khớp nhau.                              | local | —                  | Khoá `mutations.*` hai locale; test parity mọi namespace | `src/lang`                        | —      |
| AC03 | Test qua interface thật cho ít nhất một mutation mỗi namespace ở locale `en`: toast thành công và toast lỗi fallback tiếng Anh. | local | —                  | Test hook thật + MSW, locale `en`, mỗi namespace         | address, profile, order, checkout | —      |
| AC04 | Test hiện có vẫn xanh, không sửa nội dung test.                                                                                 | local | —                  | Chỉ thêm intl provider vào wrapper của 2 test (Q2)       | checkout                          | —      |
| AC05 | `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check` xanh.                                                           | local | —                  | Chạy gate                                                | Toàn repo                         | —      |

To code: AC01, AC02, AC03, AC04, AC05. External: —.

## 3. API

Không đổi API. Lỗi `ApiError` vẫn hiện message của backend; chỉ fallback (lỗi không phải `ApiError`, vd. response sai schema) dùng chuỗi đã dịch.

## 4. Screens / modules

- `(protected)/account/_lib/queries/addresses/{useSaveAddress,useDeleteAddress,useSetDefaultAddress}.ts` → namespace `address`.
- `(protected)/account/_lib/queries/profile/useUpdateProfile.ts` → `profile`.
- `(protected)/orders/_lib/queries/detail/{useCancelOrder,useRequestReturn}.ts` → `order`.
- `(protected)/checkout/_lib/queries/{useCreateOrder,useReservation}.ts` → `checkout`.

Không đổi giao diện; chỉ chữ của toast và lỗi reservation/đặt đơn đổi theo locale.

## 5. Questions and decisions

| #   | AC   | What is unclear                                  | Options                                         | Recommendation (bound to the AC)                 | Decision                                                                                                                                | Source                                               | Long-lived? |
| --- | ---- | ------------------------------------------------ | ----------------------------------------------- | ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- | ----------- |
| Q1  | AC01 | Spec nói namespace `account`; repo không có      | Tạo `account.json` / dùng `address`, `profile`  | Namespace sẵn có: `address`, `profile`           | `address` và `profile`                                                                                                                  | default: Solution nói "namespace sẵn có"; `src/lang` | no          |
| Q2  | AC04 | 2 test checkout dựng hook không có intl provider | Sửa wrapper / dịch ở component / sửa spec trước | Chỉ thêm provider vào wrapper, giữ mọi assertion | Chỉ đổi wrapper                                                                                                                         | user, 2026-12-24                                     | no          |
| Q3  | AC02 | Tên khoá                                         | Theo vị trí / theo nghĩa                        | `<ns>.mutations.<kết quả>` theo nghĩa            | `mutations.*` trong mỗi namespace                                                                                                       | default: `.claude/rules/data/localization.md`        | no          |
| Q4  | AC03 | Gây toast fallback thế nào                       | Lỗi HTTP (ra `ApiError`) / response sai schema  | Response 200 sai schema → ZodError → fallback    | Response sai schema; checkout: thiếu reservation; xoá/đặt mặc định địa chỉ và giữ chỗ (không có schema): lỗi ngoài HTTP từ auth adapter | default: `http.ts` map mọi lỗi HTTP thành `ApiError` | no          |
| Q5  | —    | Delivery target                                  | review / commit / push / pr                     | pr                                               | pr                                                                                                                                      | AGENTS.md: task `ready-for-agent` được mở PR         | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
