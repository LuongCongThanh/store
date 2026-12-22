---
status: accepted
date: 2026-11-30
implementation: done
supersedes: []
superseded-by: [0010]
---

# Skill bên ngoài giữ nguyên byte so với nguồn

## Bối cảnh

Ngày quyết định: 30/11/2026, maintainer chọn trong phiên thảo luận sau PR #156.

## Quyết định

Skill lấy từ repo bên ngoài (các entry trong `skills-lock.json`) được giữ đúng từng byte như nguồn tại `commit` đã pin. (Thay một phần bởi [ADR 0010](0010-third-party-skills-installed-globally.md): skill bên thứ ba đã có bản global cùng tên ra khỏi repo; câu này chỉ áp cho các skill bên ngoài còn ở lại.) Không định dạng, sửa chữ hay căn bảng các file này trong repo. `computedHash` là hash (lock version 2) của chính nội dung nguồn đó, nên cài lại bằng skills CLI từ `commit` đã pin cho ra cùng hash.

`.prettierignore` liệt kê từng thư mục skill bên ngoài (không loại cả `.agents/skills/`), vì skill do repo tự viết vẫn phải qua Prettier. Mirror trong `.claude/skills/` và `.github/skills/` của skill bên ngoài là symlink tới `.agents/skills/`. (Ghi chú 2026-12-07: 10 skill do workspace cài (`shared/skills.txt`) là bản chép, không phải symlink: `scripts/sync.sh` của workspace cài bằng `--copy` vì repo commit thư mục thật, và symlink thay thư mục đã track làm hỏng backup `git stash` của lint-staged. Ghi chú 2026-12-22: 10 skill này đã ra khỏi repo theo [ADR 0010](0010-third-party-skills-installed-globally.md).)

## Các phương án đã cân nhắc

- Giữ nội dung đã qua Prettier và thêm script chạy Prettier sau mỗi lần cài lại: hash khớp lại được nhưng mọi lần cài/cập nhật cần thêm một bước dễ quên.
- Chấp nhận lệch và chỉ ghi chú: lock không kiểm được nội dung sau khi cài lại, mất ý nghĩa của `commit` và `computedHash`.

## Hệ quả

- Thêm hoặc cập nhật một skill bên ngoài: cài bằng skills CLI, thêm tên thư mục vào `.prettierignore` (ba vị trí), không chạy Prettier lên nó.
- Muốn đổi nội dung skill bên ngoài thì đóng góp ở repo nguồn hoặc chép thành skill do repo tự viết với tên khác.
- PR #109 điền `computedHash` từ nội dung đã định dạng; quyết định này thay thế cách làm đó. Bằng chứng tìm commit nằm trong [report task 31](../../supporting/plan/tasks/done/31-skills-lock-integrity/report.md).

## Trạng thái triển khai

- Đã theo ADR: 10 skill bên ngoài còn ở lại repo (`delivering-tickets` và 9 skill chưa có bản global) có tên trong `.prettierignore` (ba vị trí).
- Ngày 22/12/2026, [ADR 0010](0010-third-party-skills-installed-globally.md) đưa 14 skill ra khỏi repo, trong đó có 10 skill do workspace cài vào mọi repo (`shared/skills.txt` của workspace). Phần còn lệch nằm ở mục _Trạng thái triển khai_ của ADR 0010: workspace vẫn liệt kê 10 skill đó, nên Sync PR kế tiếp sẽ đưa chúng trở lại cho tới khi workspace bỏ chúng.
