---
status: ready-for-agent
blocked-by: []
pr:
kind: refactor
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 57: Nâng các dependency major

Branch: `chore/57-major-dependency-upgrades`

Work Item: `P5-DEPS-SF` trong Phase 5 (workspace `docs/business-implementation/phases/phase-5.md`). Quyết định: workspace ADR 0006 (`docs/adr/0006-dependabot-security-first.md`).

## Problem Statement

Theo workspace ADR 0006, Dependabot không mở PR nâng major nữa; mỗi lần nâng major là việc có kế hoạch, có Ticket riêng. Trước khi cấu hình dùng chung được sync, Dependabot đã mở 6 PR major. Các PR đó đã đóng; phiên bản đích được ghi lại ở đây.

| PR đã đóng | Gói                       | Từ     | Lên   |
| ---------- | ------------------------- | ------ | ----- |
| #183       | `@hookform/resolvers`     | 5.9.2  | 7.0.9 |
| #181       | `vitest`                  | 4.1.12 | 5.1.2 |
| #176       | `actions/checkout`        | v4     | v7    |
| #175       | `actions/setup-node`      | v4     | v7    |
| #177       | `pnpm/action-setup`       | v4     | v6    |
| #178       | `actions/upload-artifact` | v4     | v7    |

## Solution

Nâng từng nhóm trong một PR riêng, đọc changelog/migration guide trước:

1. Bốn GitHub Action (workspace đã chạy `checkout@v7` và `setup-node@v7`). Kéo lên sớm hơn Phase 5 nếu GitHub ngừng hỗ trợ bản v4.
2. `vitest` 5, kèm các gói `@vitest/*` cùng major.
3. `@hookform/resolvers` 7, kiểm tra mọi form dùng `zodResolver`.

## Acceptance criteria

- [ ] Workflow trong `.github/workflows/` dùng `actions/checkout@v7`, `actions/setup-node@v7`, `pnpm/action-setup@v6`, `actions/upload-artifact@v7`; CI xanh, artifact Playwright vẫn tải được.
- [ ] `vitest` và `@vitest/*` ở major 5; `pnpm test` và coverage cho cùng kết quả như trước khi nâng.
- [ ] `@hookform/resolvers` ở major 7; validation của mọi form hiển thị lỗi như trước.
- [ ] Không bật lại PR major tự động trong `.github/dependabot.yml` (file sync từ workspace).

## Kiểm tra

- `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm build`.
- CI trên PR, gồm Tooling tests (Windows) và Production browser (Chromium).

## Comments

- 2026-12-23: Người dùng chuyển sang `ready-for-agent`. Giao sau 85. Ba PR theo ba nhóm trong Solution; ticket giữ `review` đến khi PR cuối merge.
