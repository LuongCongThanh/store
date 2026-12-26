# 89-header-mobile-horizontal-scroll: Plan

Spec: [89-header-mobile-horizontal-scroll-spec.md](89-header-mobile-horizontal-scroll-spec.md) (quyết định: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/done/89-header-mobile-horizontal-scroll/plan.md`.

## 0. Slices

| Slice | AC                                                   | Main files                         | Unit / component tests                              | E2E                | Depends on |
| ----- | ---------------------------------------------------- | ---------------------------------- | --------------------------------------------------- | ------------------ | ---------- |
| S1    | AC01, AC02, AC03, AC04, AC05, AC06, AC07, AC08, AC09 | `src/shared/components/Header.tsx` | `src/shared/components/Header.test.tsx` (không sửa) | `e2e/home.spec.ts` | —          |

## 1. Changes per AC

| AC   | Files (new / changed)              | Change                                                                                       | Strings / locale keys | Loading / error / empty |
| ---- | ---------------------------------- | -------------------------------------------------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | `src/shared/components/Header.tsx` | Chữ logo `max-[390px]:sr-only`; khoảng cách và padding của link điều hướng nhỏ hơn dưới `lg` | —                     | —                       |
| AC02 | `src/shared/components/Header.tsx` | Như AC01                                                                                     | —                     | —                       |
| AC03 | `src/shared/components/Header.tsx` | Chữ logo còn trong tên của link; link tối thiểu 44 px                                        | —                     | —                       |
| AC04 | `src/shared/components/Header.tsx` | `CountBadge`: khi trên 99, giãn theo chữ dưới 390 px                                         | —                     | —                       |
| AC05 | `src/shared/components/Header.tsx` | Ô nhập và form `min-w-0`; chữ logo `max-lg:sr-only` khi ô tìm kiếm mở                        | —                     | —                       |
| AC06 | `src/shared/components/Header.tsx` | Không đổi class có tác dụng ở các viewport này                                               | —                     | —                       |
| AC07 | `e2e/home.spec.ts`                 | Test mới                                                                                     | —                     | —                       |
| AC08 | `docs/supporting/plan/README.md`   | Dòng 89                                                                                      | —                     | —                       |
| AC09 | —                                  | Chạy gate                                                                                    | —                     | —                       |

Shared files (G1 approves each):

| File                               | Why the feature is not enough     | Default kept                                        | Consumers   |
| ---------------------------------- | --------------------------------- | --------------------------------------------------- | ----------- |
| `src/shared/components/Header.tsx` | AC nói thẳng về header dùng chung | Giao diện 390–639 px và từ 1024 px; hành vi mọi nút | Layout shop |

Ticket docs: `docs/supporting/plan/tasks/done/89-header-mobile-horizontal-scroll/spec.md`, `docs/supporting/plan/tasks/done/89-header-mobile-horizontal-scroll/plan.md`, `docs/supporting/plan/tasks/done/89-header-mobile-horizontal-scroll/report.md`.

## 2. Tests per AC

Test design: `.delivery/89-header-mobile-horizontal-scroll/test-design.json`.

| AC   | Unit / component (file: case)                                                                   | E2E (TC: case)                                                                         | Visual | Real API |
| ---- | ----------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- | ------ | -------- |
| AC01 | `src/shared/components/Header.test.tsx`: tên và đích của link, nút (jsdom không đo được layout) | `e2e/home.spec.ts` TC-HEADER-001, TC-HEADER-002: cuộn ngang bằng 0 ở 11 viewport       | —      | —        |
| AC02 | `src/shared/components/Header.test.tsx`: như AC01                                               | `e2e/home.spec.ts` TC-HEADER-001, TC-HEADER-002: không nút nào ra ngoài hay chồng nhau | —      | —        |
| AC03 | `src/shared/components/Header.test.tsx`: như AC01                                               | `e2e/home.spec.ts` TC-HEADER-003: bốn nút ≥ 44 px, tên link logo                       | —      | —        |
| AC04 | `src/shared/components/Header.test.tsx`: như AC01                                               | `e2e/home.spec.ts` TC-HEADER-004: chữ `99+` nằm trong badge, badge nằm trong màn hình  | —      | —        |
| AC05 | `src/shared/components/Header.test.tsx`: mở, gửi và đóng ô tìm kiếm                             | `e2e/home.spec.ts` TC-HEADER-005: gõ chữ, thấy đủ chữ, đóng được ở bốn viewport        | —      | —        |
| AC06 | `src/shared/components/Header.test.tsx`: như AC01                                               | Script Playwright ngoài repo so ảnh trước và sau, ảnh trong `evidence/`                | —      | —        |
| AC07 | `src/shared/components/Header.test.tsx`: không sửa, chạy lại                                    | `e2e/home.spec.ts` TC-HEADER-001 đến TC-HEADER-005                                     | —      | —        |
| AC08 | Không có test riêng: `pnpm docs:check` trong gate                                               | Như cột trước                                                                          | —      | —        |
| AC09 | Không có test riêng: các lệnh của gate                                                          | Như cột trước                                                                          | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/89-header-mobile-horizontal-scroll/evidence-map.json`.
