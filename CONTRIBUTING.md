# Đóng góp

Repo do một developer duy trì, hiện chưa nhận đóng góp từ bên ngoài. Tài liệu này để maintainer và mọi agent làm việc trong repo theo cùng quy ước GitHub, không tự đặt quy ước mỗi phiên.

## Git flow

Repo theo **một Git flow chung với Backend và CMS**: [docs/agents/git-flow.md](docs/agents/git-flow.md) (workspace ADR 0005). Branch, commit, AI attribution, PR template, merge, release, hook và branch protection đều ở đó. Hook, `commitlint.config.mjs`, `scripts/git-policy.mjs`, `scripts/check-pr-body.sh`, PR template, `pr-title.yml` và `pr-body.yml` được chép từ workspace (danh sách đầy đủ ở mục "Synced from the fashion-store workspace" của `.prettierignore`). Sửa chúng ở workspace rồi chạy `scripts/sync.sh`, không sửa ở đây.

Riêng Storefront:

- Hook: `pre-commit` chạy `pnpm run git-policy:test` và `pnpm exec lint-staged` (Prettier trên file đã stage); `pre-push` chạy `pnpm run typecheck`, bỏ qua khi branch chỉ đổi docs hoặc CI; test chạy trong CI.
- Task runner (`pnpm agent-run`) đặt tên branch theo `kind` của task: `ui` và `logic` → `feature/<NN>-<slug>`, `refactor` → `chore/<NN>-<slug>`, `docs` → `docs/<NN>-<slug>`.

## CI

`.github/workflows/ci.yml` chạy trên mọi PR và khi push vào `main`/`dev`, gồm các job: Commit message policy, Documentation, Lint & format, OpenAPI contract, Typecheck, Unit tests, Tooling tests (Windows), Unit coverage, Production build, Production browser (Chromium). Build dùng URL placeholder công khai khai báo trong workflow; không cần credential production. Job OpenAPI contract cần truy cập nguồn contract đã pin. `pr-title.yml` kiểm tiêu đề PR; `pr-body.yml` kiểm các mục của template và AI attribution.

`publish-image.yml` chạy sau khi `CI` xanh cho một lần push vào `dev` (hoặc chạy tay): build `Dockerfile` và đẩy `ghcr.io/luongcongthanh/fashion-store:dev` cùng `:sha-<7 ký tự>` lên GHCR. Máy demo tự kéo tag `dev`, nên merge PR vào `dev` là tự deploy demo. URL công khai ghi vào bản build lấy từ biến repository `DEMO_SITE_URL`.

## Quy trình làm việc

1. Đọc spec của task và diff hiện tại; làm tiếp việc đang dở trước khi nhận task khác. Việc bảo trì tương tác mà maintainer yêu cầu rõ được làm ngay trong checkout hiện tại. Task runner vẫn chỉ nhận task theo vòng đời task.
2. Tìm owner của code trong [hướng dẫn cấu trúc](docs/canonical/architecture/README.md). Giữ entry point Next.js trong `src/app`, code chỉ một route dùng trong `_lib/` của route đó, domain nhiều route dùng trong `_lib/` của route sở hữu ([ADR 0003](docs/canonical/adr/0003-route-local-screen-code.md)), UI dùng lại trong `src/shared` và hạ tầng test trong `src/testing`.
3. Với task, viết hoặc cập nhật plan. Mỗi thay đổi làm một việc trọn vẹn; khi chuyển file, sửa import, tài liệu liên quan và test trong cùng thay đổi.
4. Chạy kiểm tra hẹp trước, rồi `pnpm lint`, `pnpm format:check`, `pnpm docs:check`, `pnpm typecheck`, `pnpm test` và `pnpm build:ci` (build với `env` của job CI `build`, rồi `check:no-msw`) khi đổi source hoặc config. Chạy E2E bị ảnh hưởng khi hành vi trên browser thay đổi. Thay đổi chỉ có tài liệu: chạy `pnpm docs:check`.
5. Review diff, ghi lại kiểm tra đã chạy và giới hạn. Với task `ready-for-agent`, mọi agent tự commit, push, mở PR vào `dev`, và squash-merge khi check bắt buộc đã qua và người dùng đã xem PR và bảo merge; việc khác chỉ làm khi được yêu cầu. Không merge vào `main` ngoài release PR.

Xóa hướng dẫn lỗi thời khi chỗ thay thế đã có link từ chỉ mục tài liệu. Giữ quyết định đã chấp nhận và bằng chứng task còn dùng được; ghi rõ phần nào là bối cảnh lịch sử. Không xóa fixture, contract sinh tự động hay public asset chỉ vì quét import không thấy chỗ dùng.

## Task

Task là file Markdown cục bộ (`docs/supporting/plan/tasks/todo/<NN>-<name>/spec.md`), không dùng GitHub Issues. Trạng thái nằm ở trường `status` trong frontmatter; xem `docs/supporting/plan/README.md` và `docs/agents/issue-tracker.md`.
