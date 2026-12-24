# Ticket retro: 61-mutation-toast-i18n

| Mode | Slices | Delivery target | Spec → publish          | Batch |
| ---- | ------ | --------------- | ----------------------- | ----- |
| full | 1      | pr              | 2026-12-24 → 2026-12-24 | none  |

## Went well

- TDD đúng thứ tự: 8 test `en` đỏ vì đúng lý do (chuỗi tiếng Việt) trước khi sửa hook, sau đó xanh mà không phải sửa lại test.
- Review hai trục chạy song song trong hai agent mới, xong trong một vòng; mọi finding đều có cách xử lý, không cần hỏi lại người dùng.

## Rework

| #   | What went wrong                                                                                          | Cost                           | Cause                                                                                                                      | Possible prevention                                                                                                                |
| --- | -------------------------------------------------------------------------------------------------------- | ------------------------------ | -------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Plan vượt giới hạn 8192 ký tự, rồi `check-scope` từ chối đường dẫn thư mục                               | 2 lần viết lại mục 1 của plan  | Danh sách file dài trong bảng mà Prettier đệm cột; `check-scope` chỉ nhận đường dẫn file chính xác                         | Gotcha: danh sách file để ở bullet dưới bảng, ghi đường dẫn file đầy đủ                                                            |
| 2   | `check-test-design` đỏ cho cả 5 AC dù `check-ac-trace` xanh                                              | 1 lần sửa plan và manifest     | Capability `e2e` bật: ac-trace bắt cột E2E phải có nội dung, còn test-design bắt cột E2E có nội dung phải đi kèm layer e2e | Lỗi của flow gốc: báo lên `delivery-ticket`; trong lúc chờ, làm như ticket 63 (cột E2E ghi kiểm tra gate, thêm layer `mocked-e2e`) |
| 3   | TC-I18N-009 đỏ sai lý do lần đầu                                                                         | 1 lần viết lại test            | `createReservation` không có schema response, nên MSW trả `{}` không gây lỗi                                               | Trước khi chọn cách gây fallback, đọc request function xem có `schema.parse` không                                                 |
| 4   | Review: thiếu test cho 3 hook và một nhánh; hook test tự dựng wrapper; key lỗi giữ chỗ đặt sai namespace | 1 vòng sửa review, 8 test thêm | Plan chỉ đòi "ít nhất một mutation mỗi namespace", nên chỉ chọn 4 hook; không tìm helper render có sẵn trước khi viết test | Khi AC nói "không còn chuỗi nào trong N hook", lập kế hoạch test cho cả N hook; tìm trong `src/testing/` trước khi dựng wrapper    |
| 5   | Gate verify đỏ sau vòng sửa: AC01 hết bằng chứng                                                         | 1 lần chạy lại gate            | Đã chuyển TC-009 từ AC01 sang AC03 trong evidence-map mà không kiểm AC nào còn bằng chứng                                  | Chạy `check-ac-trace` ngay sau khi đổi evidence-map                                                                                |
| 6   | `pnpm format:check` đỏ vì `logs/vitest.json`, và một thư mục evidence có dấu phẩy trong tên              | 2 lần chạy lại                 | JSON reporter của Vitest không theo Prettier; giá trị evidence-map `"AC01, AC03"` thành tên thư mục                        | Chạy Prettier trên `logs/` sau mỗi lần ghi JSON; mỗi TC chỉ gán một AC                                                             |
| 7   | Report vượt giới hạn 10240 ký tự và thiếu bảng "How it ran", mục 4.6                                     | 2 lần chạy `check-report`      | Viết mục 4 dài trước khi đọc template report                                                                               | Đọc `templates/report.md` trước khi viết mục 4, giữ ô bảng ngắn                                                                    |

## User corrections

- Hai test checkout cũ sẽ đỏ khi hook gọi `useTranslations`, nhưng AC04 cấm sửa test. Người dùng chọn chỉ đổi wrapper (spec Q2). Spec nên lường trước điều này, vì mọi hook gọi `useTranslations` cần intl provider trong test.

## Waits

- Một câu hỏi cho người dùng ở bước code (Q2); không có chờ yêu cầu bên ngoài.
