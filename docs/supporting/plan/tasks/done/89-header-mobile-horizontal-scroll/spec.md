---
status: done
blocked-by: []
pr: 286
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 89: Header không làm trang cuộn ngang trên điện thoại

Branch: `fix/89-header-mobile-horizontal-scroll`

Cross-repo blocked by: —

## Problem Statement

Trang chủ cuộn ngang 68 px ở viewport 320 px và 13 px ở 375 px do header (số đo trong [report 88](../../todo/88-footer-mobile-touch-targets/report.md)). Trong [`Header.tsx`](../../../../../../src/shared/components/Header.tsx), ở các viewport này hàng header gồm logo, chữ "ANTIGRAVITY" và bốn nút 44 px (tài khoản, yêu thích, giỏ hàng, menu); tổng bề rộng lớn hơn màn hình.

Cùng report ghi thêm: trang chủ `en` ở đúng 768 px cuộn ngang 1 px. Nguyên nhân chưa được xác định.

## Solution

Sửa class trong `src/shared/components/Header.tsx`:

- Dưới 390 px, chữ "ANTIGRAVITY" ẩn về mặt nhìn nhưng vẫn là tên của link trang chủ (ví dụ `max-[390px]:sr-only`). Logo "A" vẫn hiện và vẫn dẫn về trang chủ.
- Giữ đủ bốn nút, mỗi nút vẫn 44 × 44 px.
- Từ 390 px đến dưới 640 px giữ nguyên giao diện.
- Xác định nguyên nhân cuộn ngang 1 px ở 768 px (`en`) và sửa.
- Ô tìm kiếm trên header đang mở ở 640–1023 px cũng không được làm trang cuộn ngang, ví dụ cho ô nhập co lại được. Việc tràn ở trạng thái này mới suy ra từ class, chưa đo: đo trước, chỉ sửa nếu có tràn.
- Từ 1024 px trở lên giữ nguyên giao diện.

Không dùng `overflow-x: hidden` hay `clip` để che phần tràn.

Ngoài phạm vi:

- Thêm nút tìm kiếm cho viewport dưới 640 px.
- Nội dung menu trên điện thoại, mega menu, ngăn giỏ hàng.
- Footer.

Thêm test E2E trong `e2e/home.spec.ts` đo `scrollWidth - clientWidth` của trang và bounding box của các nút trong header. jsdom không tính layout, nên unit test không đo được.

## Acceptance criteria

- [ ] Trang chủ, cả `vi` và `en`, không cuộn ngang ở 320, 375, 389, 390, 414, 640, 767, 768, 1024, 1280 và 1440 px, khi chưa đăng nhập và khi đã đăng nhập.
- [ ] Ở cùng các viewport và trạng thái đó, mọi nút đang hiện trong header nằm trọn trong màn hình và không chồng lên nhau hay lên link logo.
- [ ] Ở 320 và 375 px, các nút tài khoản, yêu thích, giỏ hàng và menu vẫn từ 44 × 44 px; link logo vẫn có tên chứa "ANTIGRAVITY".
- [ ] Giỏ hàng và yêu thích có badge `99+` ở 320 px: badge hiện đầy đủ và trang không cuộn ngang.
- [ ] Mở ô tìm kiếm ở 640, 767, 768 và 1023 px: trang không cuộn ngang, ô nhập và nút đóng dùng được.
- [ ] Ở 390, 1024, 1280 và 1440 px, ảnh chụp header trước và sau giống nhau; ảnh ghi trong report.
- [ ] Test E2E mới xanh; `src/shared/components/Header.test.tsx` xanh mà không sửa.
- [ ] Ticket có link trong `docs/supporting/plan/README.md`.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm build` xanh.

## Comments
