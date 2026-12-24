# Review Standards — 62 (mode main, lượt 1; base HEAD d73be5d)

Nguồn: `review-standards.diff`, CONTRIBUTING.md, docs/canonical/conventions/code-conventions.md, .claude/rules/core/solid-patterns.md, .claude/rules/core/typescript-strict-style.md, .claude/rules/process/testing.md, .claude/rules/apps/storefront.md. Mode main: cùng phiên với lúc viết code, chung ngữ cảnh.

- Env đọc qua module config (`readSiteOrigin` trong `src/shared/config/env.ts`), cùng kiểu với `readServerApiOrigin`; tham chiếu `process.env.NEXT_PUBLIC_SITE_URL` nguyên văn để Next.js inline được. Kiểu trả về rõ, không assertion. Đạt.
- Layout vẫn là Server Component, chỉ thêm một lời gọi đồng bộ; không đổi markup hay chrome. Dependency đúng chiều (`src/app` → `src/shared`). Đạt.
- Test layout theo mẫu `src/app/layout.test.tsx`: `renderToStaticMarkup`, mock Header/Footer (chỉ để bỏ provider), đọc thẻ `application/ld+json` qua DOM, `JSON.parse` thu về `unknown`; `vi.stubEnv` được dọn bởi `unstubEnvs: true` của config. Test `readSiteOrigin` dùng `loadFresh` như các test cũ, không sửa test cũ. Đạt.
- Giá trị mặc định `http://localhost:3000` trùng với `metadataBase` của root layout; giữ riêng vì root layout ngoài phạm vi (spec Q2), ghi ở report.

Finding: không có.
