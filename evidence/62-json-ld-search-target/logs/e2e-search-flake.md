# `e2e/search.spec.ts` chập chờn khi dev server biên dịch nguội (có sẵn, ngoài phạm vi)

Chromium, dev server của Playwright (`pnpm dev` + harness catalog), 2026-12-23.

- Triệu chứng 1 (4 worker): dev server log `SyntaxError: Unexpected end of JSON input` tại `JSON.parse` khi SSR `/vi/search`; trang hiện overlay lỗi của Next.js thay vì kết quả.
- Triệu chứng 2 (cả `--workers=1`): test đầu tiên mở `/vi/home` (có cảnh 3D) lúc dev server biên dịch nguội, mất khoảng 30 s; phím Enter tới trước khi header hydrate nên URL vẫn là `/vi/home`. Ba test còn lại, gồm `/vi/search?q=` của AC03, xanh ở mọi lượt.
- Dev server nguội sau mỗi lần `pnpm build` ghi lại `.next`; lượt đỏ là lượt dài (35–60 s), lượt xanh là lượt ấm (7–14 s).
- A/B xen kẽ, `--workers=1`, cùng máy, cùng lúc: layout bản `dev` 1 xanh, 1 đỏ; layout của ticket 1 xanh, 1 đỏ. Lỗi có trước thay đổi của ticket.
- Bằng chứng ở `INDEX.md`: lượt `--workers=1` xanh 4/4 ngay lần chạy đầu, không retry.
- CI không chạy spec này: CI chỉ chạy `pnpm run test:e2e:production`.

Giả thuyết, chưa xác nhận: cần bước làm ấm hoặc chờ hydrate trong spec; lỗi JSON có thể do response catalog rỗng lúc biên dịch. Không sửa trong ticket 62; đề xuất một ticket riêng.
