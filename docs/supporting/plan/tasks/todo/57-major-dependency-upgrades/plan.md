# Plan 57: Nâng các dependency major

Branch: `feature/57-major-dependency-upgrades` (từ `dev`). Một PR, mỗi nhóm một commit. Plan chi tiết: `.delivery/tickets/57-major-dependency-upgrades/57-major-dependency-upgrades-plan.md`.

## Phạm vi

- **GitHub Action:** `ci.yml`, `contract-bump.yml`, `publish-image.yml` dùng `checkout@v7`, `setup-node@v7`, `pnpm/action-setup@v6`, `upload-artifact@v7`. Job `production-browser` vẫn tắt.
- **Vitest:** `vitest` và `@vitest/coverage-v8` lên `5.1.2`; `src/testing/setup.ts` import `@testing-library/jest-dom/vitest`.
- **Resolvers:** `@hookform/resolvers` lên `7.0.9`; thêm test lỗi validation cho bảy form dùng `zodResolver`, viết và chạy xanh trên bản 5 trước khi nâng.
- **Ngoài phạm vi:** skill `vitest` còn ghi "Vitest 4.x" (sửa nó buộc gate chạy `test:tooling`, vốn đỏ ở máy này; ghi vào report để làm sau), action `docker/*`, `@vitest/eslint-plugin` (đánh số riêng, chưa có major 5), `.github/dependabot.yml`, bật lại job `production-browser` (ticket 87).

## Seams kiểm thử

- Component: submit form thiếu hoặc sai dữ liệu, đọc lỗi người dùng thấy và field được đánh dấu sai (TC-FORM-001..008).
- E2E: `e2e/auth.spec.ts` và `e2e/checkout.spec.ts` hiện có, chạy với resolvers 7.
- So sánh trước/sau: số file, số test và bảng coverage giữa Vitest 4.1.12 và 5.1.2.
- Workflow: script đọc mọi `uses:` trong `.github/workflows/`; CI trên PR chạy thật các action mới.

## Các bước

1. [x] S1: đổi version action, chuyển tiêu chí artifact sang ticket 87.
2. [x] S2: Vitest 5, setup, so sánh test và coverage.
3. [x] S3: test bảy form trên resolvers 5, nâng lên 7, chạy lại nguyên vẹn.
4. [ ] Gate, review, report, PR.

## Rủi ro

- `upload-artifact@v7` chưa chạy trên CI vì job dùng nó đang tắt; `contract-bump.yml` và `publish-image.yml` chỉ chạy sau khi merge.
- `coverage.include` của Vitest 5 khớp chính xác hơn, nên tập file trong báo cáo có thể đổi; so sánh hai báo cáo.
- `scripts/agent-run/checkout.test.ts` đỏ trên máy chạy tự động; CI là chuẩn.
