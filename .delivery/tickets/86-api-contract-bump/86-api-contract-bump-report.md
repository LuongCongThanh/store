# 86-api-contract-bump: Report — results, evidence, review

|         |                                                                                                                                       |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [86-api-contract-bump](../../../docs/supporting/plan/tasks/done/86-api-contract-bump/spec.md) — Nâng API Contract lên openapi-v0.24.0 |
| Code    | `chore/86-api-contract-bump` — commits: `git log --oneline --grep "86-api-contract-bump"`                                             |
| Date    | 2026-12-24                                                                                                                            |
| Mode    | full (slices S1, S2)                                                                                                                  |
| Results | unit 31/31 · e2e 20/20 · real API — (capability off; SSR với be-demo local 4/4, smoke real-backend 3/3)                               |

## 1. Summary

Pin chuyển `openapi-v0.9.0` → `openapi-v0.24.0` (bản mới nhất ngày 2026-12-24, người dùng chốt thay cho `v0.22.2`, Q1); `pnpm gen:api` chạy lại không tạo diff. `ProductImage.colorId` nullable; gallery hiện ảnh màu đang chọn cùng ảnh chung. Fixture E2E và `backend-client.test.ts` theo contract mới, không đổi assertion nào. Cả 6 AC pass; AC05 chạy với be-demo local đang phục vụ `v0.22.2` (Q6). Khi chạy E2E local với 4 worker, test đỏ ngẫu nhiên, kể cả trên `dev` (Q7); bằng chứng lấy từ cấu hình CI (`CI=true`, 1 worker).

## 2. Results per AC

| AC   | Short text                         | Tests                                    | Data              | Result | Evidence                  |
| ---- | ---------------------------------- | ---------------------------------------- | ----------------- | ------ | ------------------------- |
| AC01 | Pin mới nhất; `gen:api` không diff | `gen:api` + `cmp`; CI `openapi-contract` | `openapi-v0.24.0` | ✅     | Verification              |
| AC02 | Path `ENDPOINTS.contract` còn      | typecheck                                | —                 | ✅     | `INDEX.md` step:typecheck |
| AC03 | Mapper giữ `colorId: null`         | TC-IMG-001                               | DTO builder       | ✅     | `e2e/AC03/`               |
| AC04 | Ảnh màu + ảnh chung, chính đầu     | TC-IMG-002..006                          | fixture `p-1`     | ✅     | `e2e/AC04/`               |
| AC05 | SSR PLP/PDP `vi`, `en`             | probe 4 trang; smoke 3/3                 | be-demo :8080     | ✅     | `ssr-be-demo.md`          |
| AC06 | Gate root, E2E catalog             | gate verify; E2E 20/20                   | fixture mới       | ✅     | `logs/gate/verify/`       |

Evidence index: `evidence/86-api-contract-bump/INDEX.md`. Look first: `evidence/86-api-contract-bump/ssr-be-demo.md`, `e2e/pdp.spec.ts` TC-IMG-006.

### Verification

- Gate `verify` với `CI=true`: mọi bước GREEN; `verification.json`. Thêm `pnpm format:check` xanh. `gen:api` chạy lại: file giống hệt.
- TC-IMG-006 đỏ ("Expected 2, Received 0") khi bỏ phần sửa ở hook. TC-IMG-003, 005 xanh từ trước: chốt nhánh giữ nguyên.
- Ngoại lệ Q7: E2E 4 worker đỏ ngẫu nhiên cả trên `dev` `b15244f`; 1 worker xanh; `logs/e2e-parallel-flake.md`. Bằng chứng: 20 passed, không retry.
- Chưa kiểm: hiển thị ảnh chung với dữ liệu be-demo thật (ảnh local `url: null`).

## 3. External requests

Không có.

## 4. Code review

|                   |                                                                                                                     |
| ----------------- | ------------------------------------------------------------------------------------------------------------------- |
| Base              | `b15244f` (`HEAD`, chưa commit)                                                                                     |
| Diffs             | `review-standards.diff` (9 file, bỏ `generated/openapi.ts` sinh tự động); `review-spec.diff` (5 file)               |
| Mode              | parallel: hai worker riêng, mỗi worker một trục, không chia sẻ ngữ cảnh                                             |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md` + `.claude/rules/` map theo path; `testing/strategy.md`, `traceability.md` |
| Spec inputs       | spec, plan, ticket gốc, `evidence/86-api-contract-bump/`; `userRequested` rỗng                                      |
| Mechanical checks | check-state OK, check-test-design OK, check-ac-trace OK, check-scope OK, boundaries GREEN                           |
| Rounds            | 1: sửa S1 (builder DTO), P1 (`format:check` + format artifact); `review-r1` GATE GREEN, verify lại GREEN            |

### 4.1 Standards

| #   | Severity   | File:line                             | Finding                                     | Standard                              | Verdict                                              |
| --- | ---------- | ------------------------------------- | ------------------------------------------- | ------------------------------------- | ---------------------------------------------------- |
| S1  | should-fix | `catalog.mapper.test.ts:73`           | TC-IMG-001 dùng `as unknown as`             | `typescript-strict-style.md:22`       | fixed: `detailDto`/`imageDto`; 6 chỗ cũ là nợ có sẵn |
| S2  | nit        | `e2e/support/catalog-fixtures.ts:164` | `productImage` 4 tham số vị trí, có boolean | `solid-patterns.md:28` (chỉ `src/**`) | reported                                             |
| S3  | nit        | tên test mới                          | `[TC-IMG-00x]` thay vì `SF-CAT-04`          | `strategy.md:35`                      | reported: theo lệ repo; phủ SF-CAT-04                |

### 4.2 Spec

| #   | Kind           | File:line                            | Finding                                     | AC line    | Verdict                               |
| --- | -------------- | ------------------------------------ | ------------------------------------------- | ---------- | ------------------------------------- |
| P1  | missing        | gate verify                          | Chưa chạy `pnpm format:check`               | AC06       | fixed: xanh sau khi format artifact   |
| P2  | possibly wrong | `evidence/…/INDEX.md`                | TC-IMG-001..005 ghi Kind `e2e` dù là Vitest | AC03, AC04 | reported: nhãn của `collect-evidence` |
| P3  | possibly wrong | `ssr-be-demo.md:3`                   | be-demo :8080 là v0.22.2                    | AC05       | reported: quyết định Q6               |
| P4  | out of scope   | `backend-client.test.ts:154,178,186` | Ngoài `allow-test-changes`                  | AC02       | reported: Q2, chỉ đổi request         |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                                                                  | Enough? | Notes                    |
| ---- | ---------------------------------------------------------------------------------------------- | ------- | ------------------------ |
| AC01 | `cmp` sau `gen:api`; CI `openapi-contract`                                                     | yes     | CI chạy khi có PR        |
| AC02 | typecheck (`endpoints.ts:23`)                                                                  | yes     | —                        |
| AC03 | `catalog.mapper.test.ts` TC-IMG-001                                                            | yes     | `toEqual` giữ `null`     |
| AC04 | TC-IMG-002..005 (`useVariantSelection.test.ts:73,80,90,100`), TC-IMG-006 (`pdp.spec.ts:54-56`) | yes     | đủ bảng Q3               |
| AC05 | `ssr-be-demo.md`; smoke real-backend                                                           | yes     | giới hạn ảnh `url: null` |
| AC06 | gate verify + `format:check`                                                                   | yes     | E2E 1 worker (Q7)        |

### 4.4 Scope

`check-scope` OK. Shared: `generated/openapi.ts` (sinh lại; consumer `endpoints.ts`, `backend-client.ts`, mapper, fixture đều qua typecheck/test), `backend-client.test.ts` (Q2). Không file ngoài plan.

### 4.5 Requested changes

| Date | Request  | Files | Tests |
| ---- | -------- | ----- | ----- |
| —    | Không có | —     | —     |

### 4.6 Review gaps

Không có gap chạm AC, hành vi hay an toàn: giới hạn AC05 (be-demo v0.22.2, ảnh không url) đã do người dùng quyết ở Q6.

## 5. Risks and open items

| #   | Item                                                                                                             | Severity | Owner                  |
| --- | ---------------------------------------------------------------------------------------------------------------- | -------- | ---------------------- |
| R1  | E2E local 4 worker đỏ ngẫu nhiên, cả trên `dev`; job E2E của CI đang tắt (ticket 87) nên PR không có E2E trên CI | medium   | ticket 87 / người dùng |
| R2  | Sản phẩm chỉ May đo hiện giá 0 (có từ trước, ngoài phạm vi)                                                      | medium   | ticket riêng           |
| R3  | `catalog.mapper.test.ts` còn 6 `as unknown as` cũ                                                                | low      | follow-up              |
| R4  | Ticket 52 ghi "chờ endpoint tỉnh/phường": `openapi-v0.24.0` đã có `/api/v1/provinces*`                           | info     | người dùng             |

## 6. Data left on shared environments

—

## 7. Re-run

```bash
pnpm gen:api && git diff --exit-code src/shared/api/generated
pnpm exec vitest run "src/app/[locale]/(shop)/products/_lib" src/shared/api/backend-client.test.ts
CI=true pnpm exec playwright test e2e/catalog.spec.ts e2e/pdp.spec.ts e2e/search.spec.ts e2e/home.spec.ts --project=chromium
E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend
```
