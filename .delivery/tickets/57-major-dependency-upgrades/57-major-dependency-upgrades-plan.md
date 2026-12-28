# 57-major-dependency-upgrades: Plan

Spec: [57-major-dependency-upgrades-spec.md](57-major-dependency-upgrades-spec.md) (decisions and questions: spec section 5). Mode: full. Repository plan: [plan.md](../../../docs/supporting/plan/tasks/done/57-major-dependency-upgrades/plan.md).

## 0. Slices

| Slice | AC         | Main files                                                                                               | Unit / component tests | E2E                | Depends on |
| ----- | ---------- | -------------------------------------------------------------------------------------------------------- | ---------------------- | ------------------ | ---------- |
| S1    | AC01, AC04 | `.github/workflows/ci.yml`, `.github/workflows/contract-bump.yml`, `.github/workflows/publish-image.yml` | TC-DEP-001, TC-DEP-003 | —                  | —          |
| S2    | AC02       | `package.json`, `pnpm-lock.yaml`, `src/testing/setup.ts`                                                 | TC-DEP-002             | —                  | S1         |
| S3    | AC03       | `package.json`, `pnpm-lock.yaml`                                                                         | TC-FORM-001..008       | `auth`, `checkout` | S2         |

## 1. Changes per AC

| AC   | Files (new / changed)                                                                                                                                                                                                                                                                                                  | Change                                                                      | Strings / locale keys | Loading / error / empty   |
| ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- | --------------------- | ------------------------- |
| AC01 | `.github/workflows/ci.yml`, `.github/workflows/contract-bump.yml`, `.github/workflows/publish-image.yml`, `docs/supporting/plan/tasks/todo/87-resume-production-browser-ci/spec.md`                                                                                                                                    | Đổi version; chuyển tiêu chí artifact sang ticket 87                        | —                     | —                         |
| AC02 | `package.json`, `pnpm-lock.yaml`, `src/testing/setup.ts`, `delivery.config.json`                                                                                                                                                                                                                                       | Vitest 5.1.2; import `@testing-library/jest-dom/vitest`; `testExclude` (Q9) | —                     | —                         |
| AC03 | `package.json`, `pnpm-lock.yaml`, `register/RegisterForm.test.tsx`, `forgot-password/ForgotPasswordForm.test.tsx`, `login/LoginForm.test.tsx`, `reset-password/ResetPasswordForm.test.tsx`, `addresses/AddressForm.validation.test.tsx`, `profile/ProfileForm.validation.test.tsx`, `checkout/CheckoutScreen.test.tsx` | Resolvers 7.0.9; test lỗi cho mỗi form                                      | —                     | Lỗi validation giữ nguyên |
| AC04 | —                                                                                                                                                                                                                                                                                                                      | `.github/dependabot.yml` không đổi                                          | —                     | —                         |

Tracker: `docs/supporting/plan/tasks/done/57-major-dependency-upgrades/spec.md`, `docs/supporting/plan/tasks/done/57-major-dependency-upgrades/plan.md`, `docs/supporting/plan/tasks/done/57-major-dependency-upgrades/report.md`, `docs/supporting/plan/README.md`.

Shared files (G1 approves each):

| File                   | Why the feature is not enough                           | Default kept          | Consumers |
| ---------------------- | ------------------------------------------------------- | --------------------- | --------- |
| `src/testing/setup.ts` | Kiểu matcher phải mở rộng `Assertion` của Vitest 5 (Q4) | Cùng matcher lúc chạy | Mọi test  |

## 2. Tests per AC

Test design: `.delivery/57-major-dependency-upgrades/test-design.json`.

| AC   | Unit / component (file: case)                                                                                                                                                                                          | E2E (TC: case)                                                | Visual | Real API |
| ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- | ------ | -------- |
| AC01 | TC-DEP-001: script đọc mọi `uses:`, bốn action đúng major                                                                                                                                                              | CI trên PR chạy thật `checkout`, `action-setup`, `setup-node` | —      | —        |
| AC02 | TC-DEP-002: cùng số file, số test, bảng coverage trước và sau                                                                                                                                                          | Chạy đủ `pnpm test`, `pnpm test:tooling`, coverage            | —      | —        |
| AC03 | TC-FORM-001 đăng ký, TC-FORM-002 quên mật khẩu, TC-FORM-003 đăng nhập, TC-FORM-004 và TC-FORM-008 đặt lại mật khẩu, TC-FORM-005 địa chỉ, TC-FORM-006 hồ sơ, TC-FORM-007 checkout: lỗi hiện đúng, field bị đánh dấu sai | `e2e/auth.spec.ts`, `e2e/checkout.spec.ts` hiện có            | —      | —        |
| AC04 | TC-DEP-003: `.github/dependabot.yml` giống `dev`, vẫn bỏ qua semver-major                                                                                                                                              | `git diff dev` trên file này rỗng                             | —      | —        |

TC-FORM viết và chạy xanh trên resolvers 5 trước, rồi chạy nguyên vẹn trên bản 7.

## 3. Test data (capability `real-api`)

Off.

## 4. Shared-environment writes (approved at G1)

Không có.

## 5. External requests

Không có.

## 6. Test → evidence map

`.delivery/57-major-dependency-upgrades/evidence-map.json`: TC-DEP-001 → AC01, TC-DEP-002 → AC02, TC-FORM-001..008 → AC03, TC-DEP-003 → AC04.
