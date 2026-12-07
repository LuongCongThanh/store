# Tracker: task Markdown cục bộ

Owner: maintainer. File này là nguồn chuẩn cho schema và vòng đời task. GitHub chỉ dùng cho PR và review, không dùng Issues. `spec.md` giữ trạng thái; [chỉ mục plan](../supporting/plan/README.md) chỉ điều hướng.

## Schema và artifact

Task chưa hoàn tất nằm ở `docs/supporting/plan/tasks/todo/<NN>-<kebab-name>/spec.md`, task hoàn tất ở `docs/supporting/plan/tasks/done/`, ticket đã quyết định bỏ ở `docs/supporting/plan/tasks/wontfix/`. Thư mục nhóm không thay cho trạng thái chi tiết trong spec. Blocker ghi bằng đúng tên thư mục. Không đổi số hay tên thư mục chỉ để dọn tài liệu.

```yaml
---
status: todo
blocked-by: []
pr:
kind: docs # ui | logic | refactor | docs
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---
```

Parser chỉ đọc một tập con của frontmatter, không phải YAML đầy đủ: cặp `key: value` phẳng, `blocked-by` dạng inline hoặc danh sách gạch đầu dòng, và `approved.files` / `approved.commands` lồng một cấp.

- `approved` là danh sách file và lệnh người cấp thêm cho task, không phải dấu duyệt spec. Để trống hoặc `false` thì không cấp gì. Runner đọc lúc khởi động và chuyển vào biến `AGENT_APPROVED`; quyền này không mở khoá file secret hay stop file.
- `retro-turns` là số lượt người cấp thêm khi bước retro hết lượt, không phải số token hay số lượt agent đã dùng.
- `allow-test-changes: true` cho phép task refactor sửa test cũ, trong giới hạn của gate hiện hành.

Body của task delivery gồm `# Spec NN: <tiêu đề>`, dòng `Branch:`, rồi các mục Problem Statement, Solution và Acceptance criteria. Task mới tạo trong `todo/` và thêm vào chỉ mục. Khi chỉ sửa nội dung, giữ nguyên `status`.

Trước khi tiếp tục một task: đọc spec, rồi `plan.md`, `report.md`, `handoff.md` nếu có, và diff hiện tại. Với Ticket một file (`NN-slug.md`, ADR 0008 của workspace), plan và report là mục `## Kế hoạch` và `## Kết quả` của file; `metric.md` thành mục con `### Số đo`; `handoff.md` nằm ở `.agent-run/<task>/` ([runner](runner.md#guard-contract)). Đọc `GLOSSARY.md` ở gốc repo và tài liệu owner theo chủ đề; dùng đúng thuật ngữ, báo xung đột thay vì tự đổi nghĩa domain.

| Artifact     | Khi nào                                             |
| ------------ | --------------------------------------------------- |
| `plan.md`    | Trước khi viết code: các bước, seam, rủi ro         |
| `report.md`  | Trước khi implementer báo `ok`; cấu trúc ở mục dưới |
| `metric.md`  | Số đo trước/sau và bảng token                       |
| `handoff.md` | Việc còn dang dở khi lần chạy dừng                  |

Không xoá artifact khi task còn có thể resume, còn PR mở, còn là blocker, hoặc artifact là bằng chứng duy nhất. Comment thêm vào cuối mục `## Comments`, có ngày; không viết lại comment cũ. Trên GitHub, `#42` là số PR; task gọi bằng tên thư mục.

## Vòng đời delivery

`todo → ready-for-agent → in-progress → review → done`. Khi dừng giữa chừng, task có thể ở `needs-info`, `blocked` hoặc `ready-for-human`.

| Status          | Ai đặt | Nghĩa                                  |
| --------------- | ------ | -------------------------------------- |
| todo            | Người  | Cần làm rõ hoặc triage                 |
| ready-for-agent | Người  | Spec đủ rõ, mọi blocker đã done        |
| in-progress     | Agent  | Agent hoặc runner đang làm             |
| needs-info      | Script | Chờ câu trả lời, quyền hoặc quyết định |
| blocked         | Script | Phụ thuộc hoặc lỗi cần xử lý           |
| ready-for-human | Script | Dừng sau hai lần resume theo runtime   |
| review          | Agent  | PR đã mở vào `dev`, chưa merge         |
| done            | Agent  | PR đã merge                            |

Chỉ người chuyển `todo` sang `ready-for-agent`. Agent nhận task tự đặt `in-progress`, rồi `review` khi mở PR, rồi `done` sau khi PR đã merge, và cập nhật chỉ mục cùng lượt. Script hiện chỉ sửa spec và marker, nên chỉ mục có thể chậm hơn spec. Runner chọn task `ready-for-agent` theo thứ tự thư mục, khi mọi `blocked-by` đã `done`; marker PR có thể khiến runner coi một task `ready-for-agent` là `review` để không chạy trùng.

### Đóng ticket sau khi merge

Storefront đặt `done` sau khi PR đã merge, không đóng ticket trong chính PR như bước 9 của [ticket-flow](ticket-flow.md) (người dùng chốt ngày 2026-12-06). Trong lúc PR mở, ticket ở `review`.

Sau khi PR merge, mở một PR docs nhỏ vào `dev` (branch `docs/close-<NN>-<slug>`, có thể gộp nhiều ticket):

1. Đặt `status: done` trong `spec.md`; `pr:` đã có số PR từ lúc mở.
2. `git mv` thư mục từ `tasks/todo/` sang `tasks/done/` và sửa link tương đối tới nó.
3. Điền `Ngày merge` trong `report.md` theo ngày merge trên GitHub.
4. Chuyển dòng của ticket từ bảng todo sang bảng done trong [chỉ mục plan](../supporting/plan/README.md).

`pnpm docs:check` báo lỗi khi `status` không khớp thư mục hoặc khi ticket không có link trong chỉ mục. Lỗi này không bắt được ticket còn `review` dù PR đã merge; kiểm bằng `gh pr view <pr> --json state` trước khi bắt đầu việc mới.

## Triage role mapping

| Role của skill  | Status storefront                                                                                          |
| --------------- | ---------------------------------------------------------------------------------------------------------- |
| needs-triage    | todo                                                                                                       |
| needs-info      | needs-info                                                                                                 |
| ready-for-agent | ready-for-agent                                                                                            |
| ready-for-human | ready-for-human                                                                                            |
| wontfix         | Không có status riêng; ghi quyết định với người và dời cả thư mục sang `wontfix/`, giữ artifact và blocker |

Label không thay cho status delivery. Wayfinder có label riêng (mục dưới). Khi một skill nói publish hoặc fetch ticket, dùng thư mục và spec cục bộ cùng quyền trạng thái ở trên, không dùng `gh issue`.

## Report và metric

Implementer dùng cấu trúc sau và không tự điền ngày merge chưa xác minh:

```markdown
# Report NN

- **PR:**
- **Ngày merge:**

## Đã làm

## Lệch so với spec và rủi ro còn lại

## Test cũ đã chạm

## Kiểm tra

## Acceptance criteria: chạy tay

## Đề xuất cho môi trường
```

Bước retro viết mục cuối; implementer không tự viết đề xuất thay retro. Ghi lệnh, kết quả và giới hạn thật; lệnh chưa chạy không được ghi là pass.

`metric.md` có bảng `Chỉ số | Trước | Sau`. `pnpm tokens` điền mục `## Token (đo thật)` với các cột Loại, Messages, Input, Cache write, Cache read, Output và các hàng code, test, docs, other, explore-chat, TOTAL. Script đo token trước khi commit; không ghi số ước lượng như số đo thật.

## Wayfinding operations

Wayfinder là workflow ra quyết định, không phải hàng đợi delivery. Map là một spec `kind: docs` có các mục Notes, Decisions-so-far và Fog, kèm label `[wayfinder:map]`. Mỗi child có dòng `Part of <map>`, dòng `Type: research|prototype|grilling|task` và label Wayfinder; blocker vẫn ghi bằng tên thư mục.

Frontier là các child `todo` hoặc `ready-for-agent` không còn blocker, theo thứ tự trong map. Phiên Wayfinder claim child (đặt `in-progress` và assignee) ở lần ghi đầu tiên. Child được resolve bằng một comment trả lời, status `done` và một dòng trỏ tới nó trong Decisions-so-far. Ở đây `done` nghĩa là quyết định đã được ghi, không phải PR đã merge; nếu quyết định cho phép triển khai, ghi điều đó trong Notes.

Runtime loại khỏi việc chọn task delivery mọi spec có label Wayfinder (inline hoặc danh sách) hoặc có dòng `Type: research|prototype|grilling|task` trong body, kể cả khi gọi `--task`. Runtime vẫn đọc các spec này để biết blocker đã `done` chưa. Bằng chứng và giới hạn: [report ticket 11](../supporting/plan/tasks/done/11-runner-workflow/report.md).
