# 88-footer-mobile-touch-targets: Plan

Spec: [88-footer-mobile-touch-targets-spec.md](88-footer-mobile-touch-targets-spec.md) (quyết định: spec section 5). Mode: full. Plan repo: `docs/supporting/plan/tasks/done/88-footer-mobile-touch-targets/plan.md`.

## 0. Slices

| Slice | AC                                       | Main files                         | Unit / component tests                              | E2E                | Depends on |
| ----- | ---------------------------------------- | ---------------------------------- | --------------------------------------------------- | ------------------ | ---------- |
| S1    | AC01, AC02, AC03, AC04, AC05, AC06, AC07 | `src/shared/components/Footer.tsx` | `src/shared/components/Footer.test.tsx` (không sửa) | `e2e/home.spec.ts` | —          |

## 1. Changes per AC

| AC   | Files (new / changed)              | Change                                                                         | Strings / locale keys | Loading / error / empty |
| ---- | ---------------------------------- | ------------------------------------------------------------------------------ | --------------------- | ----------------------- |
| AC01 | `src/shared/components/Footer.tsx` | Link: `max-md:inline-flex max-md:min-h-11 max-md:min-w-11 max-md:items-center` | —                     | —                       |
| AC02 | `src/shared/components/Footer.tsx` | Danh sách: `max-md:mt-1 max-md:space-y-0`                                      | —                     | —                       |
| AC03 | `src/shared/components/Footer.tsx` | Chỉ biến thể `max-md:`                                                         | —                     | —                       |
| AC04 | `src/shared/components/Footer.tsx` | Ring sẵn có theo hộp mới của thẻ `a`                                           | —                     | —                       |
| AC05 | `e2e/home.spec.ts`                 | Test mới                                                                       | —                     | —                       |
| AC06 | `docs/supporting/plan/README.md`   | Dòng 88                                                                        | —                     | —                       |
| AC07 | —                                  | Chạy gate                                                                      | —                     | —                       |

Shared files (G1 approves each):

| File                               | Why the feature is not enough     | Old behaviour kept                             | Consumers                    |
| ---------------------------------- | --------------------------------- | ---------------------------------------------- | ---------------------------- |
| `src/shared/components/Footer.tsx` | AC nói thẳng về Footer dùng chung | Giao diện từ 768 px; nội dung và đích của link | Layout shop, import `Footer` |

Ticket docs: `docs/supporting/plan/tasks/done/88-footer-mobile-touch-targets/spec.md`, `docs/supporting/plan/tasks/done/88-footer-mobile-touch-targets/plan.md`, `docs/supporting/plan/tasks/done/88-footer-mobile-touch-targets/report.md`.

## 2. Tests per AC

Test design: `.delivery/88-footer-mobile-touch-targets/test-design.json`.

| AC   | Unit / component (file: case)                                                                                     | E2E (TC: case)                                                                                         | Visual | Real API |
| ---- | ----------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ------ | -------- |
| AC01 | `src/shared/components/Footer.test.tsx`: giữ nguyên tên và đích của link được đo (jsdom không đo được kích thước) | `e2e/home.spec.ts` TC-FOOTER-001: mọi link ≥ 44 × 44 px ở 390 và 767 px, `vi` và `en`                  | —      | —        |
| AC02 | `src/shared/components/Footer.test.tsx`: như AC01                                                                 | `e2e/home.spec.ts` TC-FOOTER-002: không cặp nào chồng nhau, trang không cuộn ngang                     | —      | —        |
| AC03 | `src/shared/components/Footer.test.tsx`: như AC01                                                                 | Script Playwright ngoài repo: so pixel ảnh Footer trước và sau ở 768 và 1280 px, ảnh trong `evidence/` | —      | —        |
| AC04 | `src/shared/components/Footer.test.tsx`: như AC01                                                                 | `e2e/home.spec.ts` TC-FOOTER-003: Tab qua từng link ở 390 px, ring bao trọn hộp và không bị cắt        | —      | —        |
| AC05 | `src/shared/components/Footer.test.tsx`: không sửa, chạy lại                                                      | `e2e/home.spec.ts` TC-FOOTER-001, TC-FOOTER-002, TC-FOOTER-003                                         | —      | —        |
| AC06 | Không có test riêng: `pnpm docs:check` trong gate                                                                 | Như cột trước                                                                                          | —      | —        |
| AC07 | Không có test riêng: các lệnh của gate                                                                            | Như cột trước                                                                                          | —      | —        |

## 3. Test data (capability `real-api`)

—

## 4. Shared-environment writes (approved at G1)

—

## 5. External requests

—

## 6. Test → evidence map

`.delivery/88-footer-mobile-touch-targets/evidence-map.json`.
