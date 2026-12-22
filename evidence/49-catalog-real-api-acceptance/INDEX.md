# 49-catalog-real-api-acceptance: evidence index

collect-evidence sinh bảng này. AC02 và AC07 là kiểm tay bằng curl và Chromium, không phải Playwright, nên không có file; quan sát nằm trong [bảng AC của report](../../docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md#acceptance-criteria-chạy-tay). AC01, 03, 04 và 06 chỉ đạt một phần, AC05 lỗi; các AC đó không có dòng ở đây.

| AC   | Test             | Kind | Result | First error | Files | Folder                 |
| ---- | ---------------- | ---- | ------ | ----------- | ----- | ---------------------- |
| AC02 | TC-CAT-002       | tay  | PASS   | —           | —     | `e2e/AC02/tc-cat-002/` |
| AC07 | TC-CAT-007       | tay  | PASS   | —           | —     | `e2e/AC07/tc-cat-007/` |
| AC08 | step:script:docs | step | PASS   | —           | —     | `logs/`                |
