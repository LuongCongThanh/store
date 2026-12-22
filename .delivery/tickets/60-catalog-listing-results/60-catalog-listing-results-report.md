# 60-catalog-listing-results — Report

|         |                                                                        |
| ------- | ---------------------------------------------------------------------- |
| Ticket  | `docs/supporting/plan/tasks/done/60-catalog-listing-results/report.md` |
| Code    | `fix/60-catalog-listing-results`                                       |
| Date    | 2026-12-20                                                             |
| Mode    | full                                                                   |
| Results | 702/702 Vitest, 3/3 Chromium fixture                                   |

## 1. Summary

Hai trang dùng chung kết quả và truy vấn. Giữ tiêu đề lúc tải. Bảy ca mới qua.

## 2. Results per AC

| AC   | Short text                     | Tests                                                | Data                | Result | Evidence |
| ---- | ------------------------------ | ---------------------------------------------------- | ------------------- | ------ | -------- |
| AC01 | Skeleton, retry và giữ lưới    | CatalogListingResults.test.tsx L51–63,115–119        | Fixture HTTP và MSW | ✅     | INDEX.md |
| AC02 | Thông báo en                   | CatalogListingResults.test.tsx L61–69,84–85          | Fixture HTTP và MSW | ✅     | INDEX.md |
| AC03 | Bỏ CategoryClient              | git diff và rg, CatalogListingResults.tsx L27–55     | Fixture HTTP và MSW | ✅     | INDEX.md |
| AC04 | Tổng, rỗng, xoá lọc, trang     | CatalogListingResults.test.tsx L51–119               | Fixture HTTP và MSW | ✅     | INDEX.md |
| AC05 | Query category không là bộ lọc | catalogUrlState.filters.test.ts L6–12                | Fixture HTTP và MSW | ✅     | INDEX.md |
| AC06 | Kiểm tra cấp repo              | pnpm lint, typecheck, test, format:check và boundary | Fixture HTTP và MSW | ✅     | INDEX.md |

Evidence index: `evidence/60-catalog-listing-results/INDEX.md`. Look first: `docs/supporting/plan/tasks/done/60-catalog-listing-results/report.md`.

### Verification

`.delivery/60-catalog-listing-results/logs/gate/verify/summary.md` và `.delivery/60-catalog-listing-results/verification.json`. Nhãn e2e trong INDEX gồm cả kết quả Vitest. Không chạy so sánh ảnh tự động.

## 3. External requests

Không có.

## 4. Code review

Chế độ main. Hai lượt độc lập không hoàn tất. Đã đọc riêng quy ước và tiêu chí trong cùng phiên.

### 4.1 Standards

Kiểm tra đường dẫn, import, ownership, tracker và test. Không còn vi phạm đã xác minh trong thay đổi.

### 4.2 Spec

Hai trang dùng chung kết quả và truy vấn. Giữ tiêu đề lúc tải. Bảy ca mới qua.

### 4.3 AC ↔ test

| AC   | Tests that assert the outcome                        | Enough? | Notes                          |
| ---- | ---------------------------------------------------- | ------- | ------------------------------ |
| AC01 | CatalogListingResults.test.tsx L51–63,115–119        | Có      | Skeleton, retry và giữ lưới    |
| AC02 | CatalogListingResults.test.tsx L61–69,84–85          | Có      | Thông báo en                   |
| AC03 | git diff và rg, CatalogListingResults.tsx L27–55     | Có      | Bỏ CategoryClient              |
| AC04 | CatalogListingResults.test.tsx L51–119               | Có      | Tổng, rỗng, xoá lọc, trang     |
| AC05 | catalogUrlState.filters.test.ts L6–12                | Có      | Query category không là bộ lọc |
| AC06 | pnpm lint, typecheck, test, format:check và boundary | Có      | Kiểm tra cấp repo              |

### 4.4 Scope

check-scope qua. Không sửa src/shared hay hợp đồng API.

### 4.5 Requested changes

Cấu hình delivery theo mẫu đã duyệt, giữ Husky. Kiểm tra dt onboard --verify.

## 5. Risks and open items

Cảnh báo hydration dev ở thanh tiến trình, kiểm tra production qua.

## 6. Data left on shared environments

Không ghi dữ liệu.

## 7. Re-run

```bash
pnpm test && pnpm exec playwright test e2e/catalog.spec.ts --project=chromium
```
