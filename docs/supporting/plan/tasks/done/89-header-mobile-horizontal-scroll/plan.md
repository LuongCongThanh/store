# Plan 89: Header không làm trang cuộn ngang trên điện thoại

Branch: `feature/89-header-mobile-horizontal-scroll` (từ `dev`). Một PR, không breaking change. Bản cho CLI: `.delivery/tickets/89-header-mobile-horizontal-scroll/89-header-mobile-horizontal-scroll-plan.md`.

## Nguyên nhân đã đo

- 320 và 375 px: logo kèm chữ rộng 184 px, bốn nút rộng 188 px, cộng lề 32 px là 404 px.
- 768 px, `en`: logo, link điều hướng và bốn nút cần tối thiểu 745 px dù nhãn đã xuống dòng, trong khi chỗ trống là 720 px. Nút giỏ hàng vượt mép 1 px; khi có badge là 3 px.
- Ô tìm kiếm mở: ô nhập cố định 256 px làm trang cuộn ngang 16–267 px ở 640–900 px, và 10–12 px ở 1023 px (`en`).
- Badge `99+`: chữ rộng 25 px nằm trong hình tròn 16 px, phần thừa là chữ sáng trên nền sáng nên không đọc được.

## Phạm vi

- `src/shared/components/Header.tsx`: class của link logo, hàng điều hướng, ô tìm kiếm; gộp hai badge đếm thành `CountBadge` trong cùng file.
- `e2e/home.spec.ts`: test đo header.
- `docs/supporting/plan/README.md`: dòng của ticket.
- Không làm: nút tìm kiếm dưới 640 px, nội dung menu, mega menu, ngăn giỏ hàng, Footer; không sửa `Header.test.tsx`; không dùng `overflow-x`.

## Seams kiểm thử

- E2E `e2e/home.spec.ts` trên trang chủ: TC-HEADER-001 (chưa đăng nhập), TC-HEADER-002 (đã đăng nhập), TC-HEADER-003 (44 px và tên link logo), TC-HEADER-004 (badge `99+`), TC-HEADER-005 (ô tìm kiếm mở). jsdom không tính layout nên không có unit test mới.
- `src/shared/components/Header.test.tsx` giữ nguyên và chạy lại.
- Ảnh header trước và sau ở 390, 1024, 1280 và 1440 px, so từng byte.

## Các bước

1. [x] Đo và chụp header trước khi sửa, `vi` và `en`, chưa và đã đăng nhập.
2. [x] Viết TC-HEADER-001..005, thấy đỏ, sửa `Header.tsx`, thấy xanh.
3. [x] Đo và chụp lại, so ảnh; kiểm trạng thái theo `fashion-storefront-ui-director` (header không có loading, empty, error riêng).
4. [x] Chạy gate: `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm build:ci`.

## Rủi ro

- Header dùng chung cho mọi trang shop: thay đổi chỉ có tác dụng dưới 390 px và ở 640–1023 px.
- Khi ô tìm kiếm mở ở 640–1023 px, chữ "ANTIGRAVITY.STORE" ẩn về mặt nhìn để nhường chỗ cho ô nhập.
