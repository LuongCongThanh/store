---
status: accepted
date: 2026-12-22
implementation: partial
supersedes: [0002]
superseded-by: []
---

# Skill bên thứ ba đã có bản global thì cài global, không giữ trong repo

## Bối cảnh

[ADR 0002](0002-external-skills-byte-identical-to-upstream.md) giữ mọi skill bên ngoài trong `.agents/skills/`, kèm mirror trong `.claude/skills/` và `.github/skills/`, đúng từng byte như `commit` đã pin. Trên máy của maintainer, hầu hết các skill đó đã cài global (`~/.agents/skills/`, với link trong `~/.claude/skills/`), nên mỗi agent thấy hai bản cùng tên với nội dung khác nhau. Repo be-demo đã chuyển sang cài global (ADR 0034 của be-demo).

## Quyết định

- Skill bên thứ ba **đã có bản global cùng tên** được bỏ khỏi repo: cả ba thư mục `.agents/skills/`, `.claude/skills/`, `.github/skills/`, entry trong `skills-lock.json` và dòng trong `.prettierignore`. [Danh sách skill global](../../agents/global-skills.md) ghi nguồn và lệnh cài của từng skill.
- Skill **chưa có bản global** ở lại repo và vẫn theo ADR 0002.
- Ba ngoại lệ ở lại repo dù trùng tên với một skill global:
  - `delivering-tickets`: bản vendor được pin là nền của `storefront-delivery-ticket`, `$schema` của `delivery.config.json` và lệnh `dt` của runner.
  - `vitest`: skill do repo tự viết cho Vitest của storefront; bản global cùng tên là một skill khác.
  - `storefront-delivery-ticket` và các skill khác do repo tự viết.
- `prototype` trong repo là bản của `emilkowalski/skills`; bản global cùng tên là của `mattpocock/skills`, bản mà `storefront-workflow` vốn chọn. Repo dùng bản global đó.
- Thư mục cũ `agent/skills/` (không agent nào đọc) bị xoá.

Câu bị thay ở ADR 0002: "Skill lấy từ repo bên ngoài (các entry trong `skills-lock.json`) được giữ đúng từng byte" giờ chỉ áp cho các skill bên ngoài còn ở lại repo.

## Các phương án đã cân nhắc

- **Giữ mọi skill trong repo** (ADR 0002): phiên bản được pin và mọi máy giống nhau, nhưng trên máy maintainer mỗi skill có hai bản khác nhau, và mirror symlink không nạp được trên checkout Windows không có symlink. Không chọn.
- **Chuyển mọi skill bên ngoài sang global, kể cả `delivering-tickets`**, như be-demo: repo gọn nhất, nhưng overlay và runner mất bản skill gốc đã pin. Không chọn.
- **Xoá cả skill chưa có bản global**: agent mất các skill đó trên máy chưa cài. Không chọn.

## Hệ quả

- Máy mới, hoặc agent không thấy một skill trong danh sách global, phải cài nó theo [danh sách skill global](../../agents/global-skills.md) rồi khởi động lại phiên.
- Repo không còn pin phiên bản của các skill global: mỗi máy dùng bản đang cài, và `npx skills update -g` cập nhật chúng.
- Thêm một skill bên thứ ba: đã có bản global thì chỉ ghi vào danh sách skill global; chưa có thì cài vào repo theo ADR 0002.

## Trạng thái triển khai

- Đã theo ADR: 14 skill (`api-security-review`, `code-review`, `codebase-design`, `diagnosing-bugs`, `domain-modeling`, `emil-design-eng`, `grill-with-docs`, `grilling`, `hallmark`, `prototype`, `review-animations`, `tdd`, `to-spec`, `to-tickets`) đã ra khỏi repo; `agent/skills/` đã xoá.
- Khác ADR: 10 skill do workspace `fashion-store` cài vào mọi repo (`shared/skills.txt`: `api-security-review`, `code-review`, `codebase-design`, `diagnosing-bugs`, `domain-modeling`, `grill-with-docs`, `grilling`, `tdd`, `to-spec`, `to-tickets`) vẫn nằm trong danh sách của workspace. Tới khi workspace bỏ chúng khỏi `shared/skills.txt` và khỏi phần `.prettierignore` mà `scripts/sync.sh` ghi, `sync.sh --check` của workflow `Workspace` báo lệch và Sync PR kế tiếp sẽ đưa chúng trở lại. Ticket theo dõi: chưa mở; cần một ticket ở workspace `fashion-store` cho thay đổi này (checkout workspace không có trên máy lúc quyết định). Khi PR workspace đó merge, đổi `implementation` sang `done`.
