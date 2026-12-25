---
status: in-progress
blocked-by: []
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 88: Tăng vùng bấm của link ở Footer trên điện thoại

Branch: `fix/88-footer-mobile-touch-targets`

Cross-repo blocked by: —

## Problem Statement

Trên điện thoại, các link ở Footer quá nhỏ và khó bấm. Trong [`Footer.tsx`](../../../../../../src/shared/components/Footer.tsx), mỗi link là một phần tử inline cỡ `text-sm`, không có padding hay chiều cao tối thiểu, nên vùng bấm chỉ bằng dòng chữ. [`DESIGN.md`](../../../../../../DESIGN.md) yêu cầu mobile ưu tiên target size.

## Solution

Sửa class trong `src/shared/components/Footer.tsx`, chỉ cho viewport dưới `md` (< 768 px, ví dụ bằng `max-md:`):

- Mỗi link có vùng bấm tối thiểu 44 × 44 px (CSS px). Vùng bấm thuộc chính thẻ `a`, chữ căn giữa theo chiều dọc, mép trái của chữ giữ nguyên.
- Vùng bấm của hai link không chồng lên nhau. Được chỉnh khoảng cách giữa các dòng ở viewport này.
- Focus ring bao theo vùng bấm mới.

Từ 768 px trở lên giữ nguyên giao diện.

Ngoài phạm vi:

- Nội dung, thứ tự, đích đến của link và message `vi`/`en`.
- Cỡ chữ, màu, phần statement và dòng copyright.
- Vùng bấm của link ở header, navigation hay nơi khác.

Thêm test E2E trong `e2e/home.spec.ts`: ở viewport 390 px, đo bounding box của mọi link trong `footer nav`. jsdom không tính layout, nên unit test không đo được kích thước.

## Acceptance criteria

- [ ] Ở viewport rộng 390 px và 767 px, cả `vi` và `en`, mọi link trong Footer có bounding box rộng ≥ 44 px và cao ≥ 44 px.
- [ ] Ở cùng các viewport đó, không có hai bounding box nào chồng lên nhau và trang không cuộn ngang.
- [ ] Ở 768 px và 1280 px, ảnh chụp Footer trước và sau giống nhau; ảnh ghi trong report.
- [ ] Điều hướng bằng bàn phím ở 390 px: focus ring hiện đầy đủ quanh từng link.
- [ ] Test E2E mới xanh; `src/shared/components/Footer.test.tsx` xanh mà không sửa.
- [ ] Ticket có link trong `docs/supporting/plan/README.md`.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm build` xanh.

## Comments
