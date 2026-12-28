# Report 88

- **PR:** [#282](https://github.com/LuongCongThanh/store/pull/282)
- **Ngày merge:** 2026-12-25

## Đã làm

- `src/shared/components/Footer.tsx`: dưới 768 px, mỗi link là hộp `inline-flex` cao và rộng tối thiểu 44 px, chữ căn giữa theo chiều dọc, mép trái giữ nguyên. Các dòng nằm kề nhau, không chồng. Focus ring bao theo hộp mới.
- `e2e/home.spec.ts`: TC-FOOTER-001 (kích thước), TC-FOOTER-002 (không chồng, không cuộn ngang), TC-FOOTER-003 (focus ring khi đi bằng Tab), mỗi test chạy ở `vi` và `en`.
- `docs/supporting/plan/README.md`: dòng của ticket.

## Lệch so với spec và rủi ro còn lại

- Branch là `feature/88-footer-mobile-touch-targets`, spec ghi `fix/88-footer-mobile-touch-targets`; giữ branch có sẵn.
- Footer trên điện thoại cao hơn vì mỗi link cao 44 px.
- Có sẵn từ trước: trang chủ `en` ở đúng 768 px cuộn ngang 1 px, cả trước và sau khi sửa. Ngoài phạm vi vì AC chỉ xét 390 px và 767 px.
- Có sẵn từ trước, do header: trang chủ cuộn ngang 68 px ở 320 px và 13 px ở 375 px. Đo với Footer cũ và Footer mới cho cùng kết quả; Footer không vượt mép màn hình.
- E2E chỉ chạy trên Chromium: máy này không cài Firefox và WebKit.
- Job CI production browser đang tạm tắt ([ticket 87](../../todo/87-resume-production-browser-ci/spec.md)), nên CI không chạy test E2E này.

## Test cũ đã chạm

Không có. `src/shared/components/Footer.test.tsx` giữ nguyên.

## Kiểm tra

- E2E `e2e/home.spec.ts` trên Chromium, 1 worker: 10/10. Trước khi sửa code, TC-FOOTER-001 và TC-FOOTER-003 đỏ (link cao 18 px). TC-FOOTER-002 xanh sẵn, và đỏ khi thử cách làm sai là thêm padding trên link inline.
- `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm build:ci`: xanh. Kết quả gate: `.delivery/88-footer-mobile-touch-targets/logs/gate/verify/summary.md`.

## Acceptance criteria: chạy tay

Kích thước nhỏ nhất của link ở Footer (rộng × cao, px):

| Viewport | Trước `vi` | Sau `vi` | Trước `en` | Sau `en` |
| -------- | ---------- | -------- | ---------- | -------- |
| 390 px   | 47 × 18    | 47 × 44  | 39 × 18    | 44 × 44  |
| 767 px   | 47 × 18    | 47 × 44  | 39 × 18    | 44 × 44  |

Đo thêm ở 320, 375, 414 và 1440 px: dưới 768 px mọi link vẫn từ 44 × 44 px trở lên và không chồng nhau; ở 1440 px giữ kích thước cũ. Ở mọi viewport, mép trái của chữ trùng mép cột và chữ nằm giữa vùng bấm. Số liệu ở `evidence/88-footer-mobile-touch-targets/screenshots/measure.json`.

Ảnh Footer trước và sau ở 768 px và 1280 px giống nhau từng pixel (0 pixel khác, số liệu ở `evidence/88-footer-mobile-touch-targets/screenshots/pixel-diff.json`). Phần nội dung trên Footer và nút devtools được ẩn khi chụp để ảnh ổn định.

| Viewport      | Trước                                                                                                     | Sau                                                                                                    |
| ------------- | --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| 768 px, `vi`  | ![Trước](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/before-footer-vi-768.png)  | ![Sau](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/after-footer-vi-768.png)  |
| 768 px, `en`  | ![Trước](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/before-footer-en-768.png)  | ![Sau](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/after-footer-en-768.png)  |
| 1280 px, `vi` | ![Trước](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/before-footer-vi-1280.png) | ![Sau](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/after-footer-vi-1280.png) |
| 1280 px, `en` | ![Trước](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/before-footer-en-1280.png) | ![Sau](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/after-footer-en-1280.png) |

Focus ring ở 390 px sau khi bấm Tab: [`vi`](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/after-footer-vi-390-focus.png), [`en`](../../../../../../evidence/88-footer-mobile-touch-targets/screenshots/after-footer-en-390-focus.png).

Bằng chứng: `evidence/88-footer-mobile-touch-targets/INDEX.md`.
