---
status: accepted
date: 2026-11-30
implementation: partial
supersedes: []
superseded-by: []
---

# Skill bên ngoài giữ nguyên byte so với nguồn

## Bối cảnh

Ngày quyết định: 30/11/2026, maintainer chọn trong phiên thảo luận sau PR #156.

## Quyết định

Skill lấy từ repo bên ngoài (các entry trong `skills-lock.json`) được giữ đúng từng byte như nguồn tại `commit` đã pin. Không định dạng, sửa chữ hay căn bảng các file này trong repo. `computedHash` là hash (lock version 2) của chính nội dung nguồn đó, nên cài lại bằng skills CLI từ `commit` đã pin cho ra cùng hash.

`.prettierignore` liệt kê từng thư mục skill bên ngoài (không loại cả `.agents/skills/`), vì skill do repo tự viết vẫn phải qua Prettier. Mirror trong `.claude/skills/` và `.github/skills/` của skill bên ngoài là symlink tới `.agents/skills/`.

## Các phương án đã cân nhắc

- Giữ nội dung đã qua Prettier và thêm script chạy Prettier sau mỗi lần cài lại: hash khớp lại được nhưng mọi lần cài/cập nhật cần thêm một bước dễ quên.
- Chấp nhận lệch và chỉ ghi chú: lock không kiểm được nội dung sau khi cài lại, mất ý nghĩa của `commit` và `computedHash`.

## Hệ quả

- Thêm hoặc cập nhật một skill bên ngoài: cài bằng skills CLI, thêm tên thư mục vào `.prettierignore` (ba vị trí), không chạy Prettier lên nó.
- Muốn đổi nội dung skill bên ngoài thì đóng góp ở repo nguồn hoặc chép thành skill do repo tự viết với tên khác.
- PR #109 điền `computedHash` từ nội dung đã định dạng; quyết định này thay thế cách làm đó. Bằng chứng tìm commit nằm trong [report task 31](../../supporting/plan/tasks/done/31-skills-lock-integrity/report.md).

## Trạng thái triển khai

- Đã theo ADR: 13 skill bên ngoài có tên trong `.prettierignore` (ba vị trí).
- Khác ADR: 10 skill do workspace cài vào mọi repo (`shared/skills.txt` của workspace, `installMode: copy` trong `skills-lock.json`). `scripts/sync.sh` của workspace cài bằng `--copy`, nên mirror trong `.claude/skills/` và `.github/skills/` là bản chép, không phải symlink. Các skill này cũng chưa có trong `.prettierignore`; `format:check` vẫn qua vì nội dung nguồn đã đúng định dạng Prettier.
- Ticket theo dõi: chưa có.
