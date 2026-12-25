# Review: Standards

Không có lỗi high. `Footer.tsx` không vi phạm rule nào.

1. medium, `report.md`: dẫn gate `verify` và INDEX khi hai file chưa có (gate đang chạy lúc review).
2. low, `report.md`: thiếu 320, 375, 414 và 1440 px (`ui-accessibility.md`: "Check responsiveness at a minimum of 320, 375, 414, 768 and 1440 px").
3. low, `e2e/home.spec.ts:107`: mới chạy Chromium (`testing.md`: "must not pass only thanks to a Chromium-only API").
4. low, `e2e/home.spec.ts:88`: TC-FOOTER-002 gộp hai kết quả (`testing.md`: "One test proves one main behavior/outcome").
5. smell, `e2e/home.spec.ts:118`: kiểm lại chiều cao đã có ở TC-FOOTER-001.
6. smell, `e2e/home.spec.ts:59`: `clippedRingSides` khó đọc.

Lưu ý: `pnpm lint` không lint `e2e/`; cần `pnpm lint:tooling`.
