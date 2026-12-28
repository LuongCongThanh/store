# Standards

Cách chạy: phiên chính, đọc `review-standards.diff` theo `testing.md`, `strategy.md`, `CONTRIBUTING.md`. Người review cũng là người viết code.

- S1 (should-fix, đã sửa): bảy file test mới gọi thẳng `userEvent.*`; `testing.md` yêu cầu `userEvent.setup()`.
- S2 (should-fix, đã sửa): `CheckoutScreen.test.tsx` không trả store giỏ về rỗng sau test; `testing.md` yêu cầu reset store sau mỗi test.
- S3 (nit, ghi lại): skill `vitest` còn ghi "Vitest 4.x"; để ticket sau (Q8).
- Workflow, `package.json`, lockfile: chỉ đổi version của các gói và action trong ticket.
