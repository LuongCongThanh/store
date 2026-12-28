# 85-search-e2e-cold-start-flake: Report — results, evidence, review

|         |                                                                                                                                                                         |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ticket  | [85-search-e2e-cold-start-flake](../../../docs/supporting/plan/tasks/todo/85-search-e2e-cold-start-flake/spec.md) — E2E tìm kiếm ổn định khi dev server biên dịch nguội |
| Code    | `fix/85-search-e2e-cold-start-flake` — commits: `git log --oneline --grep "85-search-e2e-cold-start-flake"`                                                             |
| Date    | 2026-12-28                                                                                                                                                              |
| Mode    | full (slice S1)                                                                                                                                                         |
| Results | unit 2/2 mới, cả app và tooling xanh · e2e 4/4, 10/10 lượt nguội · real API — (capability off)                                                                          |

## 1. Summary

Cả 5 AC đạt. Nguyên nhân là dev server biên dịch route trong lúc test đang chờ, không phải header chưa hydrate; lỗi JSON là do Next ghi đè một manifest không khóa. Playwright nay mở lần lượt ba route của luồng tìm kiếm trước test đầu tiên. Code app và `e2e/search.spec.ts` không đổi.

## 2. Results per AC

| AC   | Short text                              | Tests                                    | Data            | Result | Evidence                          |
| ---- | --------------------------------------- | ---------------------------------------- | --------------- | ------ | --------------------------------- |
| AC01 | 5 lượt sau build, 1 worker              | `warm-routes.test.ts`, search.spec 5/5   | harness catalog | ✅     | `logs/root-cause.md`, `INDEX.md`  |
| AC02 | 5 lượt, worker mặc định, không lỗi JSON | `warm-routes.test.ts`, search.spec 5/5   | harness catalog | ✅     | `logs/root-cause.md`              |
| AC03 | Không tăng timeout                      | diff                                     | —               | ✅     | `playwright.config.ts`            |
| AC04 | Report nêu nguyên nhân gốc              | `docs:check`                             | —               | ✅     | `report.md`, `logs/root-cause.md` |
| AC05 | Gate root                               | gate verify, `pnpm test`, `format:check` | —               | ✅     | `logs/gate/verify/summary.md`     |

Evidence index: `evidence/85-search-e2e-cold-start-flake/INDEX.md`. Look first: `.delivery/85-search-e2e-cold-start-flake/logs/root-cause.md`.

### Verification

- Gate `verify` với `CI=true`: GREEN; `verification.json`. Khẳng định chính: `e2e/support/warm-routes.test.ts` (thứ tự route, mỗi lúc một route, lỗi nêu tên route); `e2e/search.spec.ts:11-13`.
- Chưa kiểm: các spec `catalog`, `pdp`, `home` khi nguội với 4 worker sau khi sửa.

## 3. External requests

Không có.

## 4. Code review

|                   |                                                                                           |
| ----------------- | ----------------------------------------------------------------------------------------- |
| Base              | `dd05a85` (`HEAD`, chưa commit)                                                           |
| Diffs             | `review-standards.diff`, `review-spec.diff` (cùng nội dung: ticket chỉ đổi hạ tầng test)  |
| Mode              | main: phiên chính review hai lượt, chung ngữ cảnh, không độc lập                          |
| Standards sources | `CONTRIBUTING.md`, `code-conventions.md`, `.claude/rules/process/testing.md`              |
| Spec inputs       | spec, plan, ticket gốc; `userRequested` rỗng                                              |
| Mechanical checks | check-state OK, check-test-design OK, check-ac-trace OK, check-scope OK, boundaries GREEN |
| Rounds            | 0: không có finding nào phải đổi code                                                     |

### 4.1 Standards

| #   | Severity | File:line                         | Finding                      | Standard     | Verdict                            |
| --- | -------- | --------------------------------- | ---------------------------- | ------------ | ---------------------------------- |
| S1  | nit      | `e2e/support/warm-routes.test.ts` | Server giả trả lời sau 10 ms | `testing.md` | reported: để lộ request chồng nhau |

### 4.2 Spec

| #   | Kind           | File:line              | Finding                             | AC line  | Verdict                       |
| --- | -------------- | ---------------------- | ----------------------------------- | -------- | ----------------------------- |
| P1  | possibly wrong | `playwright.config.ts` | Solution của ticket nêu chờ hydrate | Solution | reported: Q1, bằng chứng khác |

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                    | Enough? | Notes                                 |
| ---- | ------------------------------------------------ | ------- | ------------------------------------- |
| AC01 | TC-WARM-001, TC-WARM-002; `search.spec.ts:11-13` | yes     | 5/5 lượt nguội                        |
| AC02 | TC-WARM-001 (`mostOpen` bằng 1); log của 5 lượt  | yes     | lỗi JSON tái hiện bằng phép thử riêng |
| AC03 | diff                                             | yes     | —                                     |
| AC04 | `docs:check`, đọc report                         | yes     | —                                     |
| AC05 | gate verify, `pnpm test`, `pnpm format:check`    | yes     | —                                     |

### 4.4 Scope

`check-scope` OK. Không đổi file dùng chung của app.

### 4.5 Requested changes

| Date | Request  | Files | Tests |
| ---- | -------- | ----- | ----- |
| —    | Không có | —     | —     |

### 4.6 Review gaps

Không có.

## 5. Risks and open items

| #   | Item                                                          | Severity | Owner      |
| --- | ------------------------------------------------------------- | -------- | ---------- |
| 1   | `catalog`, `pdp`, `home` vẫn có thể đỏ khi nguội với 4 worker | thấp     | maintainer |
| 2   | Mỗi lượt E2E dev mất thêm thời gian biên dịch ba route        | thấp     | —          |

## 6. Data left on shared environments

| Record   | Date | Action | Final state |
| -------- | ---- | ------ | ----------- |
| Không có | —    | —      | —           |

## 7. Re-run

```bash
pnpm exec tsx scripts/ci-env.ts build -- pnpm build
rm -rf .next/dev && pnpm exec playwright test e2e/search.spec.ts --project=chromium --workers=1
rm -rf .next/dev && pnpm exec playwright test e2e/search.spec.ts --project=chromium
pnpm exec vitest run e2e/support/warm-routes.test.ts
```
