# Plan 88: Tăng vùng bấm của link ở Footer trên điện thoại

Branch: `feature/88-footer-mobile-touch-targets` (từ `dev`). Một PR, không breaking change. Bản cho CLI: `.delivery/tickets/88-footer-mobile-touch-targets/88-footer-mobile-touch-targets-plan.md`.

## Phạm vi

- `src/shared/components/Footer.tsx`: chỉ thêm class `max-md:` cho danh sách và link.
- `e2e/home.spec.ts`: test đo bounding box, chồng lấn, cuộn ngang và focus ring.
- `docs/supporting/plan/README.md`: dòng của ticket.
- Không làm: nội dung, thứ tự, đích của link, message, cỡ chữ, màu, header và navigation; không sửa `Footer.test.tsx`.

## Seams kiểm thử

- E2E `e2e/home.spec.ts` trên trang chủ: TC-FOOTER-001 (kích thước), TC-FOOTER-002 (không chồng, không cuộn ngang), TC-FOOTER-003 (focus ring khi đi bằng Tab). jsdom không tính layout nên không có unit test mới.
- `Footer.test.tsx` giữ nguyên và chạy lại.
- Ảnh Footer trước và sau ở 768 px và 1280 px, so từng pixel.

## Các bước

1. [x] Chụp Footer trước khi sửa ở 768 px và 1280 px, `vi` và `en`.
2. [x] Viết TC-FOOTER-001..003, thấy đỏ, sửa `Footer.tsx`, thấy xanh.
3. [x] Chụp lại và so ảnh; kiểm trạng thái hai locale theo `fashion-storefront-ui-director` (Footer là nội dung tĩnh, không có loading, empty, error).
4. [x] Chạy gate: `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm build:ci`.

## Rủi ro

- Footer dùng chung cho mọi trang shop: thay đổi chỉ là class và chỉ dưới 768 px.
- Footer cao thêm trên điện thoại vì mỗi link cao 44 px.
