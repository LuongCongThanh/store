# Spec

Phiên chính tự review, không có người review độc lập. Đầu vào: spec, plan, `review-spec.diff`, `review-test-titles.txt`.

- AC01, AC02: `warm-routes.test.ts` TC-WARM-001 khẳng định đủ ba route và mỗi lúc một route; 10 lượt E2E ở `root-cause.md`.
- AC03: diff không có `timeout` mới, không có `waitForTimeout`.
- AC04: report nêu hai nguyên nhân với số đo trước và sau.
- AC05: gate verify, cùng `pnpm test` và `pnpm format:check` cho toàn app.
- Lệch có chủ ý: không thêm chờ hydrate (Q1).
