# Report 57

- **PR:** #289
- **Ngày merge:** 2026-12-28

## Đã làm

- `ci.yml`, `contract-bump.yml` và `publish-image.yml` dùng `actions/checkout@v7`, `actions/setup-node@v7`, `pnpm/action-setup@v6`, `actions/upload-artifact@v7`. Job `production-browser` vẫn tắt.
- `vitest` và `@vitest/coverage-v8` lên `5.1.2`. `src/testing/setup.ts` import `@testing-library/jest-dom/vitest`, vì entry cũ không mở rộng kiểu `Assertion` của Vitest 5 (284 lỗi `tsc`).
- `@hookform/resolvers` lên `7.0.9`. Thay đổi phá vỡ của bản 6 và 7 chỉ thuộc effect-ts và typebox, repo không dùng.
- Thêm test lỗi validation cho bảy form dùng `zodResolver` (TC-FORM-001..008); trước đó chưa form nào có.
- `delivery.config.json` có `testExclude`, để gate bỏ qua đúng test người dùng đã chấp nhận.
- Ticket 87 nhận tiêu chí kiểm artifact Playwright.

## Lệch so với spec và rủi ro còn lại

- Một PR thay cho ba PR, mỗi nhóm một commit (người dùng chốt ngày 2026-12-28).
- `upload-artifact@v7` chưa chạy trên CI vì job dùng nó đang tắt; ticket 87 kiểm.
- `contract-bump.yml` và `publish-image.yml` chỉ chạy sau khi merge vào `dev`.
- Skill `vitest` còn ghi "Vitest 4.x"; cần một thay đổi nhỏ riêng.
- Hai lỗi có từ trước, ngoài phạm vi: field checkout chưa chạm hiện lỗi tiếng Anh thô của Zod; form đăng nhập gắn `aria-invalid` vào thẻ bọc thay vì ô nhập.

## Test cũ đã chạm

Không có. `src/testing/setup.ts` chỉ đổi một dòng import.

## Kiểm tra

- Gate `verify`: lint, typecheck, test, boundaries, `docs:check`, `build:ci` xanh. Summary: `.delivery/57-major-dependency-upgrades/logs/gate/verify/summary.md`.
- Vitest 4.1.12 và 5.1.2 trên cùng code: 1651 test, 1650 xanh ở cả hai; 33 file coverage có cùng số liệu (lines 98,51%).
- `pnpm test:tooling`: chỉ `scripts/agent-run/checkout.test.ts` đỏ. Test này đỏ cả khi chưa sửa gì, vì lệnh git của máy chạy tự động không tạo `origin/dev` trong repo tạm. Người dùng chấp nhận và lấy CI làm chuẩn. Khi chạy qua công cụ `full-check` của máy đó, `scripts/agent-run/exec.test.ts` cũng đỏ vì công cụ không thu dọn tiến trình con đã bị giết; chạy trực tiếp thì xanh.
- `pnpm lint:tooling` và `pnpm format:check` xanh.
- `e2e/auth.spec.ts` và `e2e/checkout.spec.ts` (Chromium) xanh 2/2 lượt trên dev server đã ấm; lượt đầu đỏ vì biên dịch nguội.

Bằng chứng: `evidence/57-major-dependency-upgrades/INDEX.md`.

## Acceptance criteria: chạy tay

- Bỏ `zodResolver` khỏi bảy form thì cả tám TC-FORM đỏ; trả lại thì xanh.

## Đề xuất cho môi trường
