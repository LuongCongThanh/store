# Skill global

Các skill bên thứ ba dưới đây không nằm trong repo: mỗi máy cài global một lần ([ADR 0010](../canonical/adr/0010-third-party-skills-installed-globally.md)). Skill còn trong repo (`.agents/skills/`, `skills-lock.json`) theo [ADR 0002](../canonical/adr/0002-external-skills-byte-identical-to-upstream.md).

## Danh sách

| Skill                          | Nguồn                         | Dùng ở                                                               |
| ------------------------------ | ----------------------------- | -------------------------------------------------------------------- |
| `code-review`                  | `mattpocock/skills`           | review của `storefront-delivery-ticket`, agent `reviewer` của runner |
| `codebase-design`              | `mattpocock/skills`           | `storefront-workflow`: chọn interface hoặc test seam                 |
| `diagnosing-bugs`              | `mattpocock/skills`           | agent `implementer` của runner khi một gate đỏ                       |
| `domain-modeling`              | `mattpocock/skills`           | `grill-with-docs`, thuật ngữ domain                                  |
| `grill-with-docs`              | `mattpocock/skills`           | `storefront-workflow`: làm rõ hành vi nghiệp vụ                      |
| `grilling`                     | `mattpocock/skills`           | `grill-with-docs`                                                    |
| `tdd`                          | `mattpocock/skills`           | `plan-task`: test seam đã chốt; agent `implementer` build test-first |
| `to-spec`                      | `mattpocock/skills`           | `storefront-workflow`: ghi feature đã thống nhất                     |
| `to-tickets`                   | `mattpocock/skills`           | `storefront-workflow`: chia feature thành ticket                     |
| `retro`                        | `mattpocock/skills`           | runner: retro sau mỗi task                                           |
| `handoff`                      | `mattpocock/skills`           | runner: handoff khi task dừng giữa chừng                             |
| `pr`                           | `mattpocock/skills`           | runner: gợi ý viết PR body                                           |
| `api-security-review`          | `OWASP/secure-agent-playbook` | review tĩnh, read-only (`AGENTS.md`)                                 |
| `emil-design-eng`              | `emilkowalski/skills`         | `fashion-storefront-ui-director`, [UI workflow](ui-workflow.md)      |
| `prototype`                    | `mattpocock/skills`           | `storefront-workflow`, `fashion-storefront-ui-director`              |
| `review-animations`            | `emilkowalski/skills`         | `fashion-storefront-ui-director`, [UI workflow](ui-workflow.md)      |
| `hallmark`                     | `nutlope/hallmark`            | `fashion-storefront-ui-director`, [UI workflow](ui-workflow.md)      |
| `animation-vocabulary`         | `emilkowalski/skills`         | `fashion-storefront-ui-director`, [UI workflow](ui-workflow.md)      |
| `apple-design`                 | `emilkowalski/skills`         | gọi trực tiếp khi làm gesture hoặc spring                            |
| `find-animation-opportunities` | `emilkowalski/skills`         | `fashion-storefront-ui-director`                                     |
| `improve-animations`           | `emilkowalski/skills`         | `fashion-storefront-ui-director`                                     |
| `pick-ui-library`              | `emilkowalski/skills`         | `fashion-storefront-ui-director`, [UI workflow](ui-workflow.md)      |

## Cài đặt

Chạy từ thư mục home, không chạy trong repo (lệnh có `-g` không ghi vào repo, nhưng chạy ngoài repo tránh nhầm sang project scope):

```bash
npx skills add mattpocock/skills -g -s code-review -s codebase-design -s diagnosing-bugs -s domain-modeling -s grill-with-docs -s grilling -s tdd -s to-spec -s to-tickets -s prototype -s retro -s handoff -s pr -a claude-code -a codex -a github-copilot -y
npx skills add OWASP/secure-agent-playbook -g -s api-security-review -a claude-code -a codex -a github-copilot -y
npx skills add emilkowalski/skills -g -s emil-design-eng -s review-animations -s animation-vocabulary -s apple-design -s find-animation-opportunities -s improve-animations -s pick-ui-library -a claude-code -a codex -a github-copilot -y
npx skills add nutlope/hallmark -g -a claude-code -a codex -a github-copilot -y
```

Skill được cài vào `~/.agents/skills/` (Codex, Copilot) và link sang `~/.claude/skills/` (Claude Code). Kiểm tra bằng `npx skills ls -g`, rồi khởi động lại phiên agent để nó nạp skill mới. Cập nhật: `npx skills update -g`.

## Khi thiếu skill

Agent không thấy một skill trong bảng trên: cài theo mục _Cài đặt_ và nhờ người dùng khởi động lại phiên. Trong lúc chờ, làm theo workflow tương ứng của repo và không ghi là đã gọi skill đó. Plugin có bản cùng tên với tiền tố (`superpowers:…`, `agentic-awesome-skills:…`, `mattpocock-skills:…`) không thay cho skill trong bảng: gọi skill bằng tên không tiền tố.
