# ANTIGRAVITY.STORE storefront

Storefront thời trang bằng Next.js App Router, hỗ trợ tiếng Việt và tiếng Anh. Đây là app độc lập ở root; API do `be-demo` sở hữu, back-office do repo `cms` sở hữu. Catalog đọc API thật; các luồng mua hàng và tài khoản còn ở giai đoạn chuyển tiếp MSW.

## Chạy local

Dùng Node.js 24 (pin trong `.nvmrc`, ràng buộc `engines` trong `package.json`) và pnpm được pin bởi `packageManager` trong `package.json`. Khởi động `be-demo` có dữ liệu catalog trước khi duyệt sản phẩm.

```bash
corepack pnpm install --frozen-lockfile
cp .env.example .env.local
corepack pnpm dev
```

Mở `http://127.0.0.1:3000`. `.env.example` mô tả URL local và mock flag; `API_ORIGIN` là origin backend phía server; `next.config.ts` kiểm tra biến môi trường khi khởi động (schema ở `src/shared/config/env.ts`). Không có backend thì catalog không tự chuyển sang fixture. Không commit secret hoặc `.env.local`.

## Đọc tiếp

Bộ onboarding gồm trang này và năm trang sau:

- [Docs index](docs/README.md): tìm tài liệu theo câu hỏi và chủ sở hữu.
- [Overview](docs/canonical/business/overview.md): capability hiện có, real/mock và giới hạn.
- [Architecture](docs/canonical/architecture/README.md): module, data/state, locale, PWA và 3D.
- [API integration](docs/canonical/architecture/api-integration.md): proxy, contract pin và cutover.
- [Plan](docs/supporting/plan/README.md): ticket và thứ tự thực hiện; kế hoạch release liên repo ở workspace (`docs/business-implementation/plan.md`).

Khi đóng góp đọc [CONTRIBUTING](CONTRIBUTING.md); khi sửa visual đọc [design](DESIGN.md); công cụ bắt đầu từ [AGENTS](AGENTS.md).

## Kiểm tra

```bash
pnpm lint
pnpm format:check
pnpm docs:check
pnpm typecheck
pnpm test
pnpm build
```

Chạy focused checks trước. `pnpm test:e2e` dùng Playwright với HTTP catalog fixture riêng, không cần Backend. Production check dùng Chromium và Serwist thật (job CI `production-browser` đang tạm tắt, xem [ticket 87](docs/supporting/plan/tasks/todo/87-resume-production-browser-ci/spec.md)): `pnpm exec tsx scripts/ci-env.ts production-browser -- pnpm build` (lấy `env` của job CI đó, nên `.env.local` không bật MSW), sau đó chạy `pnpm check:no-msw` (build không chứa MSW) và `pnpm test:e2e:production`; Playwright tự chạy fixture và `next start` riêng. Với Backend local đang chạy (workspace `mprocs`): `pnpm build && E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend`. CI cũng chạy coverage threshold qua `pnpm test:coverage`. `pnpm gen:api` sinh type từ contract pin và cần nguồn OpenAPI. `pnpm docs:check` chạy offline để kiểm formatting, local links/anchors, consumer tài liệu đã xóa và graph task; xem phạm vi trong [runner](docs/agents/runner.md).
