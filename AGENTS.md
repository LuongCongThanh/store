# Hướng dẫn dành cho agent

## Cấu trúc dự án

- `src/app` giữ entry point và code riêng route trong `_lib/`; client, generated contract và Endpoint list ở `src/shared/api/`; schema dùng chung ở `src/shared/api/schemas/`, schema route-owned/form ở `_lib/schemas/`; request functions và mapper ở `_lib/api/` của route sở hữu; MSW ở `src/testing/msw/`. Xem [ADR 0004](docs/canonical/adr/0004-backend-code-shared-or-module.md) và [ADR 0005](docs/canonical/adr/0005-one-endpoint-list-request-functions-in-routes.md).
- Repo này là một app Next.js độc lập ở root (App Router; phục vụ khách hàng; hỗ trợ `vi` và `en`); không còn Turborepo/pnpm workspace.
- Ngoại lệ: các route `account`, `cart`, `categories`, `checkout`, `home`, `orders`, `products`, `search` và `wishlist` không có screen module riêng. Code màn hình chỉ dùng trong một route nằm trong private `_lib/` của route đó, chia theo category (`api/`, `components/`, `hooks/`, `queries/`, `schemas/`); chỉ thêm thư mục feature khi category có từ 2 feature trở lên. Route con dùng chung `_lib` của route gốc. Route cần đăng nhập (`account`, `checkout`, `orders`) nằm trong route group `(shop)/(protected)/` với một layout `AuthGuard`. Các trang `(auth)` (`login`, `register`, `forgot-password`, `reset-password`) dùng chung một `(auth)/_lib/`; session (`guard/`), store và service cũng nằm trong `(auth)/_lib/`, và `(auth)/_lib/guard/` là phần duy nhất của `(auth)/_lib` mà group khác, layout và provider được import. Domain mà nhiều route shop dùng chung nằm trong `_lib` của route sở hữu: catalog và order keys/service ở `products/_lib/`, cart ở `cart/_lib/`, wishlist ở `wishlist/_lib/`; route khác và shop chrome trong `src/shared` (header, navigation; ngoại lệ ở ADR 0003) import thẳng. Quyết định và ranh giới chi tiết ở [ADR 0003](docs/canonical/adr/0003-route-local-screen-code.md).
- Đặt file `*.test.ts(x)` cạnh mã hoặc điểm vào được kiểm thử. Vitest setup nằm ở `src/testing/setup.ts`; helper render dùng chung ở `src/testing/render.tsx`.
- Catalog đọc API thật từ `be-demo`. MSW hỗ trợ các luồng storefront đang chờ API tương ứng.
- Không import source backend; mọi lời gọi Backend đi qua client trong `src/shared/api/` (`browser-client.ts`, `server-backend-client.ts`; transport axios cũ ở `src/shared/api/legacy/http.ts`; `ApiError` ở `src/shared/api/errors/api-error.ts`).

## Nguồn sự thật

- `README.md`: phạm vi sản phẩm, chạy local và lệnh kiểm tra.
- `CONTRIBUTING.md`: branch, commit, pull request, hook và CI.
- `DESIGN.md`: hợp đồng visual và các commerce interaction checks.
- `docs/canonical/adr/`: quyết định kiến trúc; phần ở `## Trạng thái triển khai` chưa phải hành vi hiện tại.
- `docs/canonical/architecture/README.md`: cấu trúc hiện tại; `docs/canonical/architecture/api-integration.md`: transport/cutover; `docs/supporting/plan/README.md`: ticket và thứ tự thực hiện.

- Không dựa vào đường dẫn tài liệu trước khi xác nhận nó tồn tại trong checkout hiện tại.
- Nếu tài liệu và code mâu thuẫn, báo rõ thay vì tự suy diễn yêu cầu ảnh hưởng public API hoặc domain behavior.

## Cài đặt và kiểm tra

```bash
corepack pnpm install --frozen-lockfile
```

| Phạm vi   | Lệnh                                       |
| --------- | ------------------------------------------ |
| Lint file | `pnpm exec eslint <file>`                  |
| Test file | `pnpm exec vitest run <file>`              |
| Toàn app  | `pnpm lint && pnpm typecheck && pnpm test` |

```bash
pnpm lint
pnpm format:check
pnpm docs:check
pnpm typecheck
pnpm test
pnpm build
```

- Chạy kiểm tra hẹp trước, sau đó gate cấp root tương ứng với phạm vi thay đổi.
- Chỉ chạy `pnpm test:e2e` khi thay đổi browser flow hoặc hạ tầng E2E.
- Không sửa thủ công file sinh tự động như `src/shared/api/generated/openapi.ts`.

## Ranh giới triển khai

- Giữ đúng chiều phụ thuộc: `src/app` và `src/providers` → `src/shared`; `src/shared` không import `src/app` (ngoại lệ shop chrome ở ADR 0003).
- Dùng `@/*` cho import nội bộ app, ví dụ `@/shared/components/Button`.
- Không dùng parent-relative import xuyên module, deep import vào file private của module khác hoặc tạo barrel `index.ts` mới.
- Route khác import thẳng file trong `_lib` của route sở hữu domain (ADR 0003); không có danh sách public entry. `pnpm lint` chạy thêm `pnpm lint:boundaries` (`scripts/check-module-boundaries.ts`); zone giữa route group và giữa `src/shared` với `src/app` ở `eslint.boundaries.mjs`. Chi tiết ở [kiến trúc](docs/canonical/architecture/README.md#cấu-trúc-và-dependency).
- Dùng TanStack Query cho server state, Zustand cho shared client state, React Hook Form cho form và URL cho filter/sort/pagination có thể chia sẻ.
- Guard xác thực phía frontend chỉ phục vụ UX; backend phải chịu trách nhiệm enforce authorization.
- Storefront hỗ trợ hai ngôn ngữ.
- Giữ thay đổi theo vertical slice có thể kiểm thử và bổ sung test gần nhất có giá trị.

- Convention chi tiết dùng chung nằm trong `.claude/rules/`. Claude Code nạp theo phạm vi đường dẫn. Codex đọc các file phù hợp theo bản đồ trong `docs/canonical/conventions/code-conventions.md`.
- Xem bản đồ convention và checklist tại `docs/canonical/conventions/code-conventions.md`.
- `CLAUDE.md` import file này để Codex và Claude Code dùng chung nguồn hướng dẫn cấp repository.

## Quy trình task và GitHub

- Mọi agent (Codex, Claude Code, Copilot và agent khác) dùng cùng spec, trạng thái, tiêu chí nghiệm thu và quy tắc Git. Với task đã đủ điều kiện, làm lần lượt: đọc spec → lập `plan.md` bằng skill `plan-task` → triển khai và ghi `report.md` → chạy kiểm tra → review theo spec và quy tắc repo.
- Chọn một công cụ cho từng bước. Khi đổi công cụ, tiếp tục từ `spec.md`, `plan.md`, diff hiện tại và `report.md` nếu đã có. Dùng `handoff.md` nếu lần chạy trước để lại. Kiểm tra lại bước nào đã hoàn thành trước khi làm tiếp.

- Task chưa hoàn tất nằm trong file Markdown cục bộ `docs/supporting/plan/tasks/todo/<NN>-<tên>/spec.md`, không dùng GitHub Issues. Task hoàn tất ở `docs/supporting/plan/tasks/done/`, ticket đã quyết định bỏ ở `docs/supporting/plan/tasks/wontfix/`. Schema, vòng đời, quyền status và ngoại lệ Wayfinder: `docs/agents/issue-tracker.md`; index điều hướng: `docs/supporting/plan/README.md`; vận hành: `docs/agents/runner.md`.
- Chỉ nhận task có `status: ready-for-agent` và mọi `blocked-by` đã `done`. Agent nhận task tự chuyển status của task đó `in-progress` → `review` khi mở PR → `done` sau khi PR đã merge (bằng một PR docs nhỏ, theo [tracker](docs/agents/issue-tracker.md#đóng-ticket-sau-khi-merge)), và cập nhật index cùng lượt. Không tự chuyển task `todo` sang `ready-for-agent`.
- Tạo branch từ `dev` theo `<type>/<NN>-<slug>` (hoặc `<type>/<slug>`; slug nói rõ tính năng); dùng Conventional Commits.
- Feature/fix target `dev`; `main` chỉ nhận release PR từ `dev`.
- Không ghi tên AI tool/model/agent/assistant hoặc AI attribution trong commit, PR, review hay comment; hook và CI enforce các tên phổ biến.
- Khi làm task `ready-for-agent`, mọi agent được tự tạo branch, commit, push và mở PR vào `dev`, không cần hỏi lại. Squash-merge chỉ sau khi CI xanh **và** người dùng đã xem PR và bảo merge (`docs/agents/git-flow.md` mục 7). Không merge vào `main`. Ngoài task, chỉ làm các thao tác git này khi người dùng yêu cầu.
- `agent-run` thực hiện từng task theo thứ tự trong checkout hiện tại, không tạo worktree. Agent tương tác được chạy song song các task có mọi `blocked-by` đã `done`, mỗi task một Git worktree trên branch riêng từ `dev`; rebase lên `dev` mới nhất trước khi merge và xóa worktree sau khi xong. Xử lý task đang dở trước khi chuyển sang task khác.
- `agent-run` vẫn để script tự làm branch, commit, push và mở PR; script không merge.
- Mọi agent được sửa `AGENTS.md`, `CLAUDE.md`, `.claude/rules/`, `docs/agents/issue-tracker.md` khi task yêu cầu. Guard (`.claude/agent-guard.json`) luôn chặn stop file `.agent-stop` và file secret (`.env`, `.env.*`); phase plan và review giữ giới hạn vai trò riêng.
- Không sửa file sync từ workspace (có comment "Synced from the fashion-store workspace", danh sách trong `.prettierignore`). Sửa ở workspace; sau khi merge, người dùng chạy `scripts/sync.sh --pr`.

- Đọc `GLOSSARY.md` nếu có theo chủ đề và tài liệu owner hiện tại trước khi đặt tên domain; báo xung đột thay vì tự đổi nghĩa. Glossary API thuộc `be-demo`; thuật ngữ kỹ thuật CMS thuộc repo `cms`. Không bắt buộc các sibling repo có mặt trong checkout frontend.

## AI skills và cấu hình

- `AGENTS.md` là hướng dẫn dùng chung; `CLAUDE.md` là entrypoint chuyển tiếp. Copilot và các agent khác cần theo cùng quy ước, không thay thế chúng bằng hướng dẫn từ repo sibling.
- Chọn skill theo nhu cầu: `storefront-workflow` cho làm rõ/tracker, `plan-task` cho bước lập plan đã được workflow yêu cầu, `fashion-storefront-ui-director` cho UI, `feature` cho implementation, `vitest` cho test, và `api-security-review` chỉ cho review tĩnh/read-only.
- Giao hoặc tiếp tục ticket trong phiên tương tác: dùng `storefront-delivery-ticket`, kế thừa `delivering-tickets` với tracker và rule của repo. `--onboard` cấu hình lần đầu; `agent-run` giữ orchestration hiện có.
- `api-security-review` không cho phép gọi service, chạy scanner/active test hoặc dùng credentials. UI guard chỉ phục vụ UX; không coi đó là authorization phía server.
- `.agents/skills/` là nguồn chuẩn của project skills. Những skill được expose cho Claude Code và Copilot có bản mirror chọn lọc trong `.claude/skills/` và `.github/skills/`.
- Skill bên thứ ba đã có bản global (như `code-review`, `tdd`, `grill-with-docs`, `api-security-review`, `prototype`, `hallmark`) không nằm trong repo: cài global theo [danh sách skill global](docs/agents/global-skills.md) ([ADR 0010](docs/canonical/adr/0010-third-party-skills-installed-globally.md)). Agent không thấy một skill có tên ở đó thì cài theo file đó và nhờ người dùng khởi động lại phiên; trong lúc chờ, làm theo workflow tương ứng của repo và không ghi là đã gọi skill.
- Sửa skill tại `.agents/skills/`, cập nhật các mirror đã chọn trong cùng thay đổi và so sánh toàn bộ file (kể cả references, `diff -r`) trước khi hoàn tất. Không sửa riêng một bản mirror.
- Mirror của skill do repo tự viết là thư mục chép thật, không phải symlink: checkout Windows không bật symlink ghi symlink thành file text, và agent không nạp được skill. Mirror của skill bên ngoài theo [ADR 0002](docs/canonical/adr/0002-external-skills-byte-identical-to-upstream.md).
- Giữ nguyên cấu hình, quyền, hooks và workflow theo định dạng riêng của từng nền tảng. Không sao chép settings cục bộ, quyền hoặc đường dẫn tuyệt đối giữa repo/máy.

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may all differ from your training data. Read the relevant guide in `node_modules/next/dist/docs/` (resolved from this file's directory; in monorepos the `next` package may not be visible from the repo root) before writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at `node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a diff only re-creates the uncommitted change; committing it with your work keeps the tree clean.

<!-- END:nextjs-agent-rules -->

Khối dưới dành cho Codex; Claude Code và Copilot có khối cùng nội dung trong `CLAUDE.md` và `.github/copilot-instructions.md`, chỉ khác cách gọi skill và adapter. `dt onboard --verify` chỉ kiểm marker của khối. Chạy lại `dt onboard --write-blocks` sẽ thay nội dung bằng template của skill gốc (gọi `delivering-tickets`): sau đó đặt lại tên `storefront-delivery-ticket` trong cả ba file.

<!-- delivering-tickets:start -->

## Ticket delivery

- To deliver or resume a ticket, use the project skill `storefront-delivery-ticket` (`.agents/skills/storefront-delivery-ticket/`): `$storefront-delivery-ticket <KEY>`. It runs the vendored `delivering-tickets` skill (`.agents/skills/delivering-tickets/`, pinned in `skills-lock.json`) with the storefront's rules on top; do not use a global `delivering-tickets` for a ticket here.
- Config: `delivery.config.json`. Ticket state: `.delivery/<key>/state.json`. Ticket docs: `.delivery/tickets/<KEY>/`. Evidence: `evidence/<KEY>/`. Project lessons: `docs/supporting/delivery/gotchas/`.
- Never edit `state.json` by hand: phase changes go through `dt transition-state`, other fields through `dt set-state`; `dt start-run` prints the `dt` path to use.
- The base skill's adapter for this agent: `reference/agents/codex.md` inside `.agents/skills/delivering-tickets/`.

<!-- delivering-tickets:end -->
