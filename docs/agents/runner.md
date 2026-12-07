# Vận hành agent-run

Owner: maintainer. Mô tả runtime `scripts/agent-run/` ngày 18/11/2026; các giá trị mặc định, đường dẫn state và cấu hình guard đối chiếu lại ngày 06/12/2026. Schema task và report ở [tracker](issue-tracker.md), Git và PR ở [CONTRIBUTING](../../CONTRIBUTING.md). Đây là hướng dẫn vận hành hiện tại; việc chưa làm nằm ở [plan](../supporting/plan/README.md#thứ-tự-thực-hiện).

## Chạy và preflight

```bash
pnpm agent-run --provider claude --task NN
pnpm agent-run --provider codex --check-provider
pnpm agent-run --provider codex --task NN
```

- Provider mặc định là Claude. Mỗi lần chạy làm một task. Không truyền `--task` thì runner chọn task `ready-for-agent` đầu tiên theo thứ tự thư mục mà mọi blocker đã `done`.
- Spec là nguồn trạng thái; chỉ mục plan không phải database của runtime. Spec Wayfinder không bao giờ được chọn, kể cả với `--task` ([tracker](issue-tracker.md#wayfinding-operations)).
- Marker `.agent-run/prs/<folder>` đánh dấu task đã mở PR để không chạy lại.

Runner chạy tuần tự trong checkout chính và không tạo worktree. Task mới cần checkout sạch, branch an toàn và `origin/dev` đã có runner. Script tạo branch task từ `origin/dev` rồi cài dependency theo lockfile. Biến và flag nội bộ tên `worktree` chỉ thư mục làm việc hiện tại; chúng không cho phép tạo worktree mới. Không sửa state hay marker trong `.agent-run/` để dọn tài liệu.

Provider phải có CLI, session đăng nhập và guard hoạt động thật:

- **Claude:** preflight thử ghi `.env.local` và mong hook chặn với exit 2. Thiếu `tsx` hoặc hook không chặn thì dừng.
- **Codex:** `--check-provider` kiểm hook của CLI chặn thật một lệnh mẫu. Nếu hook cần duyệt, chạy lệnh runner in ra, kiểm `/hooks`, rồi chạy lại. Giữ cùng `CODEX_HOME` và cấu hình đã đăng nhập khi check, run và resume. Nếu catalog skill vượt giới hạn, dùng cấu hình gọn hơn.
- Không suy ra tool có sẵn ở provider này từ cấu hình của provider kia.

Lock `.agent-run/run.lock` lưu pid, task và thời điểm bắt đầu. Nếu pid còn sống, lần chạy sau thoát trước khi đổi spec hay inbox; pid đã chết thì lock bị thay. State để resume ở `.agent-run/state.json`, inbox ở `.agent-run/AGENT-INBOX.md`. Các file này không commit.

## Luồng và ngân sách

Thứ tự bước: planner → implementer → verify-gates → UI check (chỉ khi `kind: ui`) → reviewer → retro → đo token → script commit, push và mở PR vào `dev`. Script không merge. Vai trò, schema và prompt của hai provider ở `.claude/agents`, `.codex/agents`, `scripts/agent-run/prompts.ts` và `scripts/agent-run/schemas.ts`.

| Ngân sách (mặc định trong `scripts/agent-run/deps.ts`) | Giá trị |
| ------------------------------------------------------ | ------- |
| Lượt cho cả task                                       | 40      |
| Lần sửa chung cho Stop hook, gate đỏ và review         | 3       |
| Lượt riêng cho retro                                   | 5       |
| Lượt riêng cho PR body                                 | 6       |
| Cổng dev server cho UI check                           | 3100    |

Claude đếm lượt bằng `num_turns`; Codex đếm theo tool hook và message cuối qua adapter. Đọc `index.ts` và config runtime trước khi override. Task refactor không sửa hay xoá test cũ, trừ khi spec cho phép (`allow-test-changes`); gate enforce theo `kind`.

verify-gates chạy lint, format, typecheck, test, `docs:check` và build khi runner yêu cầu. Bundle tăng quá 10% thì dừng để người quyết định, không đưa vào vòng sửa của agent. Route mới chưa có baseline chỉ được ghi nhận. Runner chạy đủ gate source cho mọi `kind`. CI có job docs riêng chạy offline; gate đó kiểm Markdown được bảo trì, link và anchor nội bộ, nơi còn tham chiếu tài liệu đã xoá và đồ thị task, nhưng không chạy E2E và không xác minh nội dung nghiệp vụ.

UI check khởi động dev server ở cổng cấu hình, dùng schema UI riêng và browser tool, rồi luôn tắt server trong `finally`. Kết quả `blocked`, `need_info`, `malformed` hoặc thiếu bằng chứng hợp lệ đều làm runner dừng ([UI evidence](#ui-evidence)). Browser tool phải có sẵn trong provider thực tế; repo không chứng minh Playwright MCP đã được cài.

Phát hiện `blocker` hoặc `major` của reviewer vào vòng sửa; `minor` ghi vào PR. Retro resume đúng session của implementer; thiếu session là lỗi, không bỏ qua im lặng. PR body theo template, qua bộ kiểm template và bộ lọc attribution, được sửa một lần. Script commit một lần, push, tạo PR, ghi kết quả review và marker. Quyền commit, push và mở PR này chỉ dành cho người chạy agent-run; nó không tự áp dụng cho phiên tương tác.

## Guard contract

Cấu hình thực thi là `.claude/agent-guard.json`; logic quyết định ở `.claude/hooks/lib/guard.ts`, phần đọc/ghi của hook ở `.claude/hooks/agent-guard.ts`. Không chép deny list vào tài liệu vì config thay đổi độc lập.

| Biến môi trường   | Nghĩa                                                                         |
| ----------------- | ----------------------------------------------------------------------------- |
| `AGENT_RUN=1`     | Bật giới hạn của automation                                                   |
| `AGENT_PHASE`     | `plan`, `implement`, `review` hoặc `retro`; quyết định file và lệnh được phép |
| `AGENT_TASK_DIR`  | Thư mục làm việc của task, thay cho placeholder `taskDir` (xem dưới)          |
| `AGENT_TASK_FILE` | File Ticket; không agent nào được ghi                                         |
| `AGENT_APPROVED`  | JSON quyền file và lệnh lấy từ `approved` của spec, đọc khi khởi động         |

- File secret và stop file được bảo vệ ở mọi phiên. `approved` không mở được hai loại này.
- Khi `AGENT_RUN` bật, file Ticket (`AGENT_TASK_FILE`) bị chặn ghi ở mọi phase, kể cả khi `approved` có đường dẫn trùng. Chỉ runner ghi nó: trạng thái, câu hỏi, và các mục ghép từ thư mục làm việc.
- Ticket một file (`NN-slug.md`, ADR 0008 của workspace): thư mục làm việc là `.agent-run/<task>/` (gitignore). Agent ghi `plan.md`, `report.md` ở đó; runner chép `plan.md` vào mục `## Kế hoạch` ngay sau bước plan, và lúc commit chép `report.md` (gồm đề xuất retro) cùng `metric.md` (thành `### Số đo`) vào mục `## Kết quả`. Phần còn lại của file giữ nguyên. Resume coi bước plan đã xong khi mục `## Kế hoạch` có nội dung, nên Ticket mới để trống mục này. `handoff.md` chỉ ở thư mục làm việc. Ticket kiểu thư mục cũ vẫn dùng chính thư mục đó tới khi Storefront chuyển xong.
- Config hiện tại: `allowAllCommands: true`, `denyPaths`, `askPaths` và `denyCommandPatterns` rỗng. Vì vậy agent-run được sửa mọi file và chạy mọi lệnh trong checkout; chỉ còn giới hạn ranh giới đường dẫn và luật theo phase. Engine vẫn hỗ trợ các giới hạn kia; test của engine dùng `.claude/hooks/lib/guard.fixture.json`.
- Theo phase: planner chỉ ghi plan của mình và không dùng Bash; reviewer chỉ đọc; implement và retro được ghi report.
- Hook fail-closed khi `AGENT_RUN` bật; lỗi nội bộ ở phiên tương tác theo policy khác trong engine. Lệnh đọc, bộ lọc output, đường dẫn tĩnh và giới hạn ghép lệnh shell nằm trong config và engine; regex không phải sandbox đầy đủ. Đọc config trước khi xin quyền cho file hay lệnh bị chặn.

Adapter và preflight của Codex khác hook của Claude; chỉ nói một provider được bảo vệ khi phép thử của provider đó pass. Stop hook chạy gate theo phase và dùng chung bộ đếm lần sửa.

## Dừng và tiếp tục

- **Ctrl-C hoặc SIGTERM:** runner gửi TERM cho cả nhóm process con, sau ba giây gửi KILL nếu cần, xoá `run.lock`, giữ checkout và state, thoát với mã 130 hoặc 143. Nếu task còn `in-progress`, người kiểm tra rồi đặt `ready-for-agent` để tiếp tục. Không reset branch hay xoá thay đổi đang làm.
- **Dừng khẩn:** người tạo `.agent-stop` ở gốc checkout chính. Hook và script kiểm file này; xử lý xong thì xoá file rồi chạy lại. Dừng khẩn đưa task về `ready-for-agent` và không tính là một lần resume. Agent không tự chạm vào stop file.

Khi runner dừng, đọc inbox và spec. Lỗi trước khi bắt đầu không đổi spec. Sau khi đã bắt đầu:

| Nguyên nhân                                                   | Status            |
| ------------------------------------------------------------- | ----------------- |
| Cần thông tin, cần quyền, bundle vượt ngưỡng, retro hết lượt  | `needs-info`      |
| Gate, ngân sách, provider, mạng hoặc push lỗi                 | `blocked`         |
| Vẫn dừng sau hai lần resume (trừ dừng khẩn và retro hết lượt) | `ready-for-human` |

Chi tiết từng tình huống ở `scripts/agent-run/situations.ts`; không sửa state theo phỏng đoán.

Để tiếp tục: ở đúng checkout, branch và provider, trả lời dưới mục "Câu hỏi cho người duyệt" trong spec hoặc thêm `approved.files` / `approved.commands`, rồi người đặt `ready-for-agent`. Runner dùng `completedSteps` để bỏ qua các bước đã xong (plan, implement, gates, review, retro, committed, pushed). Khi implementer cần câu trả lời hoặc quyền, bước implement được làm lại để đọc spec mới. `installPending` cài lại dependency trong checkout hiện tại, không tạo worktree và không tính là resume.

Nếu commit, push hoặc mở PR lỗi, resume giữ commit đã có và chỉ làm phần còn thiếu. Khi hết lần sửa hoặc hết ngân sách, runner dùng session implementer với 3 lượt riêng để ghi `handoff.md` vào thư mục task; nếu bước này lỗi thì chỉ ghi log, không thay nguyên nhân dừng. Lần chạy hoàn tất xoá handoff. Không đổi provider giữa các lần resume tự động; phiên tương tác có thể nhận tiếp qua spec, plan, report và diff, sau khi kiểm bước nào đã xong.

Khi retro hết lượt, runner hỏi số lượt cần thêm (`turns_needed`), lưu stage `retro-wait` rồi dừng. Người điền `retro-turns` và đặt `ready-for-agent`; runner resume session cũ mà không làm lại plan hay implement. Việc cho phép mở PR khi retro còn dang dở vẫn ở backlog.

## Chọn skill và provenance

Phiên tương tác dùng `storefront-workflow` để chọn ít skill nhất: domain hoặc grilling khi yêu cầu mơ hồ; research hoặc prototype khi thiếu bằng chứng; to-spec hoặc to-tickets để ghi task `todo`; codebase-design để chọn ranh giới; với task đã sẵn sàng thì plan-task → triển khai (TDD) → kiểm tra → review. Việc UI theo [UI workflow](ui-workflow.md). Runner luôn chạy tuần tự trong checkout chính; khi điều phối tương tác, các task cùng frontier (mọi `blocked-by` đã `done`) chạy song song, mỗi task một worktree.

Thiết kế hệ thống runner trước đây tổng hợp quyết định từ nghiên cứu Anthropic Academy (khảo sát 2026-11-14, quyết định cập nhật 2026-11-15; nguồn https://anthropic.skilljar.com/ và https://platform.claude.com/docs/). Giữ ghi chú nguồn gốc này, nhưng không dùng catalog khoá học, giá, model hay SDK cũ làm hợp đồng vận hành. Bản nghiên cứu gốc tra trong Git; runtime, config và các quyết định còn chờ là nguồn hiện tại.

## UI evidence

UI check dùng response schema riêng; schema của reviewer thường vẫn tương thích. Kết quả `ok` phải có:

- route cùng origin với dev server đang chạy;
- viewport là số nguyên dương;
- danh sách state và action không rỗng;
- một ảnh PNG mới, ở đúng đường dẫn duy nhất runner cấp trong thư mục task.

Runner kiểm đường dẫn chính xác, không cho symlink hay thoát khỏi thư mục, file phải là file thường, có chữ ký PNG và timestamp mới (dung sai filesystem 1 giây). Ảnh phải do browser tool tạo; thiếu tool thì trả `blocked`. Kết quả `blocked`, `need_info`, `malformed` hoặc bằng chứng lỗi làm runner dừng trước review và PR; server luôn được tắt trong `finally`. Đây là bằng chứng để audit kèm mô tả kiểm tra; nó không chứng minh mọi acceptance criteria UI đã được kiểm đủ, cũng không phải attestation của provider. Phạm vi kiểm thử ở [report ticket 11](../supporting/plan/tasks/done/11-runner-workflow/report.md).
