# Delivery onboarding — storefront

Ngày 2026-12-19 (cập nhật lên 0.6.0 ngày 2026-12-22, lên 0.6.1 ngày 2026-12-23, lên 0.6.3 ngày 2026-12-24, lên 0.7.0 ngày 2026-12-27, `dt onboard --verify` đạt) · delivering-tickets 0.7.0 · Claude, Codex, Copilot.

## 1. Scan result

Dùng lại cấu trúc Next.js độc lập, pnpm, tracker Markdown và các skill trong repo. Không thay đổi các bản cài global trùng lặp.

## 2. Commands and project scripts

Dùng script trong package.json cho lint, format, typecheck, test, build, docs và tooling. Dùng pnpm exec cho ESLint, Vitest và Playwright theo file.

## 3. Capabilities

Bật kiểm tra boundary, Vitest related và Playwright Chromium. Giữ typecheck toàn app. Kiểm tra riêng i18n theo namespace và API theo contract TypeScript. Chỉ chạy backend thật theo quyền của từng ticket. Chưa bật so sánh hình ảnh, kiểm tra a11y tự động hay thu thập media.

## 4. Hooks and guards

Giữ Husky cho commitlint, pre-commit và pre-push theo workspace. Không cài hook trùng hoặc thay đổi guard của từng công cụ.

## 5. Docs and paths

Dùng docs/agents/issue-tracker.md cho trạng thái và docs/supporting/plan/tasks cho spec gốc. CLI lưu bản dẫn xuất trong .delivery. Xem delivery.config.json để tìm ADR, quy ước và tài liệu test.

## 6. Created or changed

Người dùng duyệt tạo delivery.config.json theo mẫu storefront, tài liệu này và các khối hướng dẫn trong AGENTS.md, CLAUDE.md và .github/copilot-instructions.md.
