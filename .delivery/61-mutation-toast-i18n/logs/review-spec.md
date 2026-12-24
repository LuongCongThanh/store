# Review Spec, vòng 1

Agent mới, đọc spec digest, `spec.md` tracker, plan, `review-spec.diff` (base 228ddb9), `review-test-titles.txt`, evidence-map và `ac-trace.txt`.

| AC   | Assertion                                                                                                                                  | Verdict                                |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------- |
| AC01 | `useReservation.test.tsx:108`, `useCreateOrder.test.tsx:125,133,134`; đọc tĩnh 8 hook, không còn chuỗi có dấu                              | enough qua đọc tĩnh; weak về test (P1) |
| AC02 | `locale-parity.test.ts:26,29`                                                                                                              | enough                                 |
| AC03 | `useSaveAddress.test.tsx:68,80`; `useUpdateProfile.test.tsx:56,68`; `useCancelOrder.test.tsx:59,71`; `useCreateOrder.test.tsx:125,133,134` | enough                                 |
| AC04 | Test cũ `useCreateOrder.test.tsx:71-103`, `useReservation.test.tsx:51-95` không đổi assertion                                              | enough, kèm P2                         |
| AC05 | `logs/gate/verify/summary.md` GREEN; `logs/format.log`                                                                                     | enough                                 |

## Findings

- P1 (missing, thấp): `useDeleteAddress`, `useSetDefaultAddress`, `useRequestReturn` và nhánh `updated` của `useSaveAddress` không có test; AC01 chỉ được chứng minh bằng đọc tĩnh.
- P2 (out of scope, nhẹ): hai test checkout có thêm tham số `locale` trong helper và một `describe` mới, nhiều hơn "chỉ đổi wrapper" của Q2; không assertion cũ nào đổi. Nên ghi rõ trong PR.
- P3 (possibly wrong, nhẹ): TC-I18N-009 gây fallback bằng `getAccessToken` ném lỗi, khác cách Q4 đã chốt.

Verdict: đạt spec, không có gì chặn merge.

## Xử lý (vòng 1)

P1: thêm TC-I18N-011..017, nên cả 8 hook có test thành công và fallback ở `en`. P2: giữ, ghi R3 trong report và trong PR. P3: Q4 ghi thêm lỗi ngoài HTTP cho các hook không có schema response.
