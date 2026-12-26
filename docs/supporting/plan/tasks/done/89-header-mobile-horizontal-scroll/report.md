# Report 89

- **PR:** [#286](https://github.com/LuongCongThanh/store/pull/286)
- **Ngày merge:** 2026-12-25

## Đã làm

- `src/shared/components/Header.tsx`:
  - Dưới 390 px, chữ "ANTIGRAVITY" ẩn về mặt nhìn (`max-[390px]:sr-only`) và vẫn là tên của link trang chủ. Link logo có vùng bấm tối thiểu 44 × 44 px.
  - Từ 768 đến 1023 px, khoảng cách giữa logo và điều hướng còn 16 px, padding ngang của hai link điều hướng còn 8 px.
  - Khi ô tìm kiếm mở ở 640–1023 px, ô nhập co lại được và chữ logo ẩn về mặt nhìn để nhường chỗ. Ô nhập rộng 256 px, hẹp nhất 145 px ở 768 px (`vi`).
  - Dưới 390 px, badge `99+` giãn theo chữ. Badge từ 1 đến 99 giữ nguyên. Hai badge dùng chung `CountBadge` trong cùng file.
- `e2e/home.spec.ts`: TC-HEADER-001 đến TC-HEADER-005.
- `docs/supporting/plan/README.md`: dòng của ticket.

## Nguyên nhân cuộn ngang ở 768 px

Ở 768 px, điều hướng desktop bắt đầu hiện. Bản `en` cần tối thiểu 745 px cho logo, điều hướng và bốn nút, kể cả khi nhãn đã xuống dòng, trong khi hàng chỉ có 720 px. Nút giỏ hàng vượt mép màn hình 1 px; khi có badge là 3 px. Bản `vi` có nhãn ngắn hơn nên vừa đủ.

## Lệch so với spec và rủi ro còn lại

- **Còn lỗi ở 1024 px:** bản `en` với ô tìm kiếm đang mở vẫn cuộn ngang 17 px (19 px khi đã đăng nhập), như trước khi sửa. Spec giữ nguyên giao diện từ 1024 px và chỉ xét ô tìm kiếm mở ở 640–1023 px, nên lỗi này để lại, chưa có ticket.
- **Còn lỗi từ 390 px:** badge `99+` vẫn bị cắt chữ như trước. Spec giữ nguyên giao diện ở 390–639 px và từ 1024 px, nên bản sửa chỉ có tác dụng dưới 390 px. Muốn sửa ở mọi viewport thì bỏ tiền tố `max-[390px]:` trong `CountBadge`.
- Nhãn điều hướng ở 768 px vẫn xuống hai dòng như trước.
- Branch là `feature/89-header-mobile-horizontal-scroll`, spec ghi `fix/89-header-mobile-horizontal-scroll`; giữ branch có sẵn.
- E2E chỉ chạy trên Chromium: máy này không cài Firefox và WebKit.
- Job CI production browser đang tạm tắt ([ticket 87](../../todo/87-resume-production-browser-ci/spec.md)), nên CI không chạy test E2E này.

## Test cũ đã chạm

Không có. `src/shared/components/Header.test.tsx` giữ nguyên.

## Kiểm tra

- E2E `e2e/home.spec.ts` trên Chromium, 1 worker: 19/19. Trước khi sửa code, cả 9 test TC-HEADER đỏ. TC-HEADER-002 (`en`) khi đó đỏ vì test tìm sai nhãn của form đăng nhập; phần tràn của trạng thái này đã đo riêng, xem bảng dưới.
- `pnpm lint`, `pnpm lint:tooling`, `pnpm typecheck`, `pnpm test` (842/842), `pnpm format:check`, `pnpm docs:check`, `pnpm build:ci`: xanh. Kết quả gate: `.delivery/89-header-mobile-horizontal-scroll/logs/gate/verify/summary.md`.

## Acceptance criteria: chạy tay

Số px trang cuộn ngang, chưa đăng nhập / đã đăng nhập. Cột "Sau" là số lớn nhất của cả hai locale và hai trạng thái:

| Viewport | Trước `vi` | Trước `en` | Sau |
| -------- | ---------- | ---------- | --- |
| 320 px   | 68 / 68    | 68 / 68    | 0   |
| 375 px   | 13 / 13    | 13 / 13    | 0   |
| 389 px   | 0 / 0      | 0 / 0      | 0   |
| 390 px   | 0 / 0      | 0 / 0      | 0   |
| 414 px   | 0 / 0      | 0 / 0      | 0   |
| 640 px   | 0 / 0      | 0 / 0      | 0   |
| 767 px   | 0 / 0      | 0 / 0      | 0   |
| 768 px   | 0 / 0      | 1 / 3      | 0   |
| 1024 px  | 0 / 0      | 0 / 0      | 0   |
| 1280 px  | 0 / 0      | 0 / 0      | 0   |
| 1440 px  | 0 / 0      | 0 / 0      | 0   |

Khi ô tìm kiếm mở:

| Viewport | Trước `vi` | Trước `en` | Sau |
| -------- | ---------- | ---------- | --- |
| 640 px   | 143 / 143  | 151 / 143  | 0   |
| 767 px   | 16 / 16    | 16 / 16    | 0   |
| 768 px   | 203 / 205  | 265 / 267  | 0   |
| 1023 px  | 0 / 0      | 10 / 12    | 0   |

Sau khi sửa, ở các viewport trong hai bảng không nút nào ra ngoài màn hình hay chồng lên nút khác hoặc link logo. Số liệu ở `evidence/89-header-mobile-horizontal-scroll/screenshots/measure.json`.

Ảnh header trước và sau ở 390, 1024, 1280 và 1440 px giống hệt nhau (16 cặp, cùng SHA-256, xem `evidence/89-header-mobile-horizontal-scroll/screenshots/screenshot-compare.json`). Phần nội dung dưới header và nút devtools được ẩn khi chụp để ảnh ổn định.

| Trạng thái                    | Trước                                                                                                       | Sau                                                                                                      |
| ----------------------------- | ----------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| 390 px, `vi`, chưa đăng nhập  | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-guest-390.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-guest-390.png)  |
| 390 px, `vi`, đã đăng nhập    | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-user-390.png)   | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-user-390.png)   |
| 390 px, `en`, chưa đăng nhập  | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-guest-390.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-guest-390.png)  |
| 390 px, `en`, đã đăng nhập    | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-user-390.png)   | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-user-390.png)   |
| 1024 px, `vi`, chưa đăng nhập | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-guest-1024.png) | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-guest-1024.png) |
| 1024 px, `vi`, đã đăng nhập   | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-user-1024.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-user-1024.png)  |
| 1024 px, `en`, chưa đăng nhập | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-guest-1024.png) | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-guest-1024.png) |
| 1024 px, `en`, đã đăng nhập   | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-user-1024.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-user-1024.png)  |
| 1280 px, `vi`, chưa đăng nhập | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-guest-1280.png) | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-guest-1280.png) |
| 1280 px, `vi`, đã đăng nhập   | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-user-1280.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-user-1280.png)  |
| 1280 px, `en`, chưa đăng nhập | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-guest-1280.png) | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-guest-1280.png) |
| 1280 px, `en`, đã đăng nhập   | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-user-1280.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-user-1280.png)  |
| 1440 px, `vi`, chưa đăng nhập | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-guest-1440.png) | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-guest-1440.png) |
| 1440 px, `vi`, đã đăng nhập   | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-vi-user-1440.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-vi-user-1440.png)  |
| 1440 px, `en`, chưa đăng nhập | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-guest-1440.png) | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-guest-1440.png) |
| 1440 px, `en`, đã đăng nhập   | [Trước](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/before-en-user-1440.png)  | [Sau](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-en-user-1440.png)  |

Badge `99+` ở 320 px: [`vi`](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-badge99-vi-320.png), [`en`](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-badge99-en-320.png). Ô tìm kiếm mở ở 768 px: [`vi`](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-search-vi-768.png), [`en`](../../../../../../evidence/89-header-mobile-horizontal-scroll/screenshots/after-search-en-768.png).

Bằng chứng: `evidence/89-header-mobile-horizontal-scroll/INDEX.md`.
