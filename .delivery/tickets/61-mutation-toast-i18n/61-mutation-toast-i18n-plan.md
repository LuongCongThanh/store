# 61-mutation-toast-i18n: Plan

Spec: [61-mutation-toast-i18n-spec.md](61-mutation-toast-i18n-spec.md) (decisions and questions: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/todo/61-mutation-toast-i18n/plan.md`.

## 0. Slices

| Slice | AC                           | Main files                                                      | Unit / component tests                                                                                                                                           | E2E | Depends on |
| ----- | ---------------------------- | --------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | --- | ---------- |
| S1    | AC01, AC02, AC03, AC04, AC05 | 8 hook của account, orders, checkout; `src/lang/{vi,en}/*.json` | `locale-parity.test.ts`, `useSaveAddress.test.tsx`, `useUpdateProfile.test.tsx`, `useCancelOrder.test.tsx`, `useCreateOrder.test.tsx`, `useReservation.test.tsx` | —   | —          |

## 1. Changes per AC

| AC   | Files (new / changed)    | Change                                               | Strings / locale keys                                     | Loading / error / empty        |
| ---- | ------------------------ | ---------------------------------------------------- | --------------------------------------------------------- | ------------------------------ |
| AC01 | Danh sách AC01 dưới bảng | 8 hook dùng `useTranslations('<ns>.mutations')`      | `address`, `profile`, `order`, `checkout` → `mutations.*` | `ApiError` giữ message backend |
| AC02 | Danh sách AC02 dưới bảng | Khoá hai locale; test parity                         | như AC01                                                  | —                              |
| AC03 | Danh sách AC03 dưới bảng | `TestIntlProvider`; test hook `en` qua MSW           | —                                                         | Toast thành công, fallback     |
| AC04 | Danh sách AC04 dưới bảng | Wrapper thêm `TestIntlProvider` (Q2); thêm case `en` | —                                                         | —                              |
| AC05 | Danh sách AC05 dưới bảng | Gate repo; tracker                                   | —                                                         | —                              |

Files:

- AC01: src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useSaveAddress.ts, src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useDeleteAddress.ts, src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useSetDefaultAddress.ts, src/app/[locale]/(shop)/(protected)/account/_lib/queries/profile/useUpdateProfile.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useCancelOrder.ts, src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useRequestReturn.ts, src/app/[locale]/(shop)/(protected)/checkout/_lib/queries/useCreateOrder.ts, src/app/[locale]/(shop)/(protected)/checkout/_lib/queries/useReservation.ts
- AC02: src/lang/vi/address.json, src/lang/en/address.json, src/lang/vi/profile.json, src/lang/en/profile.json, src/lang/vi/order.json, src/lang/en/order.json, src/lang/vi/checkout.json, src/lang/en/checkout.json, src/lang/locale-parity.test.ts
- AC03: src/testing/render.tsx, src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useSaveAddress.test.tsx, src/app/[locale]/(shop)/(protected)/account/_lib/queries/profile/useUpdateProfile.test.tsx, src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useCancelOrder.test.tsx, src/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useRequestReturn.test.tsx, src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useDeleteAddress.test.tsx, src/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useSetDefaultAddress.test.tsx
- AC04: src/app/[locale]/(shop)/(protected)/checkout/_lib/queries/useCreateOrder.test.tsx, src/app/[locale]/(shop)/(protected)/checkout/_lib/queries/useReservation.test.tsx
- AC05: docs/supporting/plan/tasks/todo/61-mutation-toast-i18n/spec.md, docs/supporting/plan/tasks/todo/61-mutation-toast-i18n/plan.md, docs/supporting/plan/tasks/todo/61-mutation-toast-i18n/report.md, docs/supporting/plan/README.md

Shared files (G1 approves each):

| File                   | Why the feature is not enough                                      | Default kept                          | Consumers                           |
| ---------------------- | ------------------------------------------------------------------ | ------------------------------------- | ----------------------------------- |
| src/testing/render.tsx | Test hook cần intl context có catalog `en`; helper test dùng chung | `renderWithProviders` vẫn locale `vi` | Mọi test dùng `renderWithProviders` |

## 2. Tests per AC

Test design: `.delivery/61-mutation-toast-i18n/test-design.json`.

| AC   | Unit / component (file: case)                                                          | E2E (TC: case)                                                                 | Visual | Real API |
| ---- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ | ------ | -------- |
| AC01 | Test `en` của AC03 qua cả 8 hook (TC-I18N-002..017)                                    | Rà ký tự tiếng Việt (`grep -P`) trên 8 hook: 0 dòng                            | —      | —        |
| AC02 | locale-parity.test.ts: TC-I18N-001 cùng namespace, cùng tập khoá                       | Gate `pnpm test` toàn repo: parity chạy cùng 108 file                          | —      | —        |
| AC03 | Mỗi hook một test thành công và một test fallback `en`: TC-I18N-002..017 (8 hook)      | Gate `pnpm test` toàn repo 718/718; không có spec Playwright vì flow không đổi | —      | —        |
| AC04 | Test hiện có của useCreateOrder.test.tsx, useReservation.test.tsx xanh với wrapper mới | Gate `pnpm test` toàn repo: test cũ xanh                                       | —      | —        |
| AC05 | step:lint, step:typecheck, step:tests                                                  | Gate `pnpm format:check` xanh                                                  | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/61-mutation-toast-i18n/evidence-map.json`: TC-I18N-001 → AC02; TC-I18N-002..008 → AC03; TC-I18N-009 → AC01; test hiện có của hai file checkout → AC04; `step:*` → AC05.
