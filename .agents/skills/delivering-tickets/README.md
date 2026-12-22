# delivering-tickets

Dùng Claude Code, Codex hoặc GitHub Copilot để xử lý một ticket Jira, GitHub issue hoặc file Markdown từ lúc đọc yêu cầu đến khi tạo PR và CI xanh. Sau đó agent hỏi bạn trước khi merge. Công cụ `dt` lưu tiến độ trong project để bạn có thể tiếp tục ở phiên khác.

## Bắt đầu

Nếu chưa cài skill, xem [cách cài nhanh](#cài-nhanh-bằng-một-lệnh). Mở agent tại thư mục gốc project và chọn một trong các cách sau.

| Agent | Ví dụ |
| --- | --- |
| Codex | `$delivering-tickets PROJ-260` |
| Claude Code | `/delivering-tickets https://github.com/org/repo/issues/45` |
| GitHub Copilot | `Use the /delivering-tickets skill for docs/tickets/login.md` |

Bạn cũng có thể nói “làm ticket PROJ-260” hoặc “làm tiếp #45”. Lần đầu, agent quét project, tự cấu hình phần thông thường và gom các thay đổi cần quyền riêng để hỏi một lần. Thêm `--onboard` để rà lại cấu hình. [Hướng dẫn onboarding](reference/onboarding.md) mô tả từng bước.

Agent tự xử lý các lựa chọn kỹ thuật đã rõ và tiếp tục qua các bước [kiểm tra quyết định](SKILL.md#gates). Bạn có thể yêu cầu dừng tại một bước cụ thể.

| Bước | Khi nào cần bạn trả lời? |
| --- | --- |
| G1 | Yêu cầu còn mơ hồ hoặc có thay đổi quan trọng như làm mất tương thích hay ghi dữ liệu lên môi trường chung ngoài quyền đã cấp. |
| GΔ | Nguồn mới làm thay đổi phạm vi hoặc hành vi mà bạn chưa xác nhận. |
| G2 | Còn rủi ro chưa giải quyết, thiếu quyền truy cập hoặc có thay đổi ngoài phạm vi. |
| Merge | PR đã sẵn sàng và CI xanh trên phiên bản mới nhất. Agent chờ bạn đồng ý trước khi merge. |

Bạn có thể giới hạn công việc bằng “chỉ review”, “chỉ commit ở local” hoặc “chỉ push, không tạo PR”. Skill lưu giới hạn trong `deliveryTarget` để phiên sau tiếp tục đúng phạm vi. `pushMode` chỉ quyết định thời điểm push. Với ticket cũ, agent đọc lại các quyết định đã lưu trước khi thực hiện thao tác ghi. Merge luôn cần bạn đồng ý cho đúng PR và revision.

Chỉ cần nói “làm PROJ-260”. Agent tự commit, push nhánh ticket, tạo hoặc cập nhật PR và [theo dõi CI](reference/pr-ci.md). Nếu CI lỗi do ticket, agent sửa, kiểm thử, review và push lại. Mặc định này áp dụng cả với cấu hình cũ `git.flow: "push"` trừ khi bạn hoặc quy định dự án giới hạn phạm vi. Khi đổi agent, chờ phiên trước lưu tiến độ và dừng ghi. Mở cùng thư mục, giữ đúng nhánh và dùng lại mã ticket. Phiên mới khôi phục các quyết định đã lưu và hỏi tiếp những điểm còn mở.

Khi theo dõi PR, `publish` là bước cuối trong `state.json`. Agent lưu trạng thái CI và lựa chọn giữ PR mở trong thư mục Git cục bộ để tránh tạo commit mới. Các phiên dùng chung bản clone sẽ nhớ lựa chọn đó. Khi đổi máy hoặc clone khác, agent cần đối chiếu lại với PR và lịch sử quyết định. Lệnh `dt publication --key PROJ-260` chỉ đọc bản ghi gần nhất. Agent dùng kết nối GitHub hoặc Azure DevOps để kiểm tra trạng thái trực tiếp.

## Kiểm tra một ticket

Các ví dụ sau dùng bản cài global. Với bản cài theo project, thay thư mục home bằng thư mục gốc project. Chạy từ thư mục gốc project đã cấu hình.

```powershell
$dt = Join-Path $HOME '.agents/skills/delivering-tickets/bin/dt.exe'
& $dt verification-plan --key PROJ-260
& $dt check-verification --key PROJ-260
& $dt metrics --key PROJ-260
```

```bash
dt="$HOME/.agents/skills/delivering-tickets/bin/dt"
"$dt" verification-plan --key PROJ-260
"$dt" check-verification --key PROJ-260
"$dt" metrics --key PROJ-260
```

`verification-plan` xem trước các bước. `check-verification` kiểm tra bản ghi hiện có. Cả hai lệnh đều không chạy test. Để tạo bản ghi, agent chạy [phase 4](phases/4-verify.md) với toàn bộ ticket và các E2E spec trong kế hoạch. Lần chạy có `--files` chỉ tạo báo cáo riêng trong `logs/gate/verify-partial/`.

| Kết quả | Cách xử lý |
| --- | --- |
| `NOT_RUN` | Xem `required` và lý do trong `verification.json`. Bổ sung lệnh hoặc test còn thiếu nếu bắt buộc. Nếu chưa có bản ghi, chạy verify đầy đủ. |
| `STALE` hoặc thiếu báo cáo | Kiểm tra thay đổi, chạy lại verify đầy đủ và cập nhật bằng chứng trước khi duyệt. |
| `VERIFICATION OK` | Bản ghi khớp với các đầu vào mà CLI kiểm tra. Xem thêm từng tiêu chí nghiệm thu trong báo cáo trước G2. |
| `AGENT unknown` | Chạy lại `start-run` với `--agent codex`, `--agent claude` hoặc `--agent copilot`. |
| `COMPANION DRIFT` | Kiểm tra bản `SKILL.md` theo [hướng dẫn xử lý companion](reference/companion-skills.md#resolution-failures). |

Xem [quy tắc kiểm chứng theo đường dẫn](reference/verification.md), [cách tính metrics](reference/state.md#delivery-metrics), [bộ tình huống đánh giá](evals/README.md), [thuật ngữ](GLOSSARY.md) và [hướng dẫn dành cho agent](SKILL.md).

## Yêu cầu

- Git và `curl` (có sẵn trên Windows 10 trở lên, macOS và hầu hết bản Linux).
- Ít nhất một agent có trên `PATH`: `claude`, `codex` hoặc `copilot`.

Không cần Node.js. Mọi lệnh của skill nằm trong một file thực thi là `dt`; installer tải bản dành cho máy bạn từ GitHub Releases và kiểm tra SHA-256 trước khi dùng. Nếu không tải được bản phát hành, installer tự build `dt` từ mã nguồn khi máy có [Rust](https://rustup.rs).

## Cài nhanh bằng một lệnh

Lệnh này clone [bản phát hành](https://github.com/LuongCongThanh/delivery-ticket/releases) mới nhất của skill (lần sau chạy lại thì nó cập nhật), tải `dt`, tạo link cho Claude Code và cài companion skill. Chạy xong, khởi động lại phiên agent.

| Phạm vi | Global (mọi project trên máy) | Chỉ project hiện tại (chạy ở thư mục gốc project) |
| --- | --- | --- |
| Skill nằm ở | `~/.agents/skills/delivering-tickets` | `<project>/.agents/skills/delivering-tickets` |
| Link cho Claude Code | `~/.claude/skills/delivering-tickets` | `<project>/.claude/skills/delivering-tickets` |
| Companion skill | clone vào `~/.agents/companions/`, link cho từng agent | dùng bản global nếu đã có, nếu chưa thì cài vào project |

### macOS / Linux (hoặc Git Bash trên Windows)

```bash
# Global
curl -fsSL https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.sh | bash

# Chỉ project hiện tại
curl -fsSL https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.sh | bash -s -- --project
```

### Windows (PowerShell)

```powershell
# Global
irm https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.ps1 | iex

# Chỉ project hiện tại
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.ps1))) -Project
```

### Khi repo còn private

`raw.githubusercontent.com` chỉ hoạt động với repo public. Khi `curl` không tải được `dt`, installer thử lại bằng `gh`. Với repo private, tải script qua [GitHub CLI](https://cli.github.com/) đã đăng nhập (`gh auth login`, rồi `gh auth setup-git` để `git clone` dùng cùng tài khoản):

```bash
# macOS / Linux: global, thêm "-s -- --project" sau bash để cài cho project
gh api repos/LuongCongThanh/delivery-ticket/contents/install.sh -H "Accept: application/vnd.github.raw" | bash
```

```powershell
# Windows: global
gh api repos/LuongCongThanh/delivery-ticket/contents/install.ps1 -H "Accept: application/vnd.github.raw" | Out-String | iex

# Windows: chỉ project hiện tại
& ([scriptblock]::Create((gh api repos/LuongCongThanh/delivery-ticket/contents/install.ps1 -H "Accept: application/vnd.github.raw" | Out-String))) -Project
```

### Tuỳ chọn

| bash | PowerShell | Tác dụng |
| --- | --- | --- |
| `--project` | `-Project` (hoặc `$env:DT_SCOPE='project'` khi dùng `\| iex`) | chỉ cài cho project |
| `--dir <path>` | `-Dir <path>` | project ở thư mục khác thư mục hiện tại |
| `--dry-run` | `-DryRun` | chỉ clone/cập nhật skill, lấy `dt` và in kế hoạch, chưa link, chưa cài |
| `DT_REF=<branch>` | `$env:DT_REF='<branch>'` | cài từ một branch hoặc tag; mặc định là bản phát hành mới nhất |
| `DT_REPO=<url>` | `$env:DT_REPO='<url>'` | cài từ fork hoặc mirror |
| `DT_RELEASE_BASE=<url>` | `$env:DT_RELEASE_BASE='<url>'` | tải `dt` từ mirror: `<url>/v<version>/<file>`, và `<url>/latest` chứa tag mới nhất |

Khi cài cho project, `.agents/skills/delivering-tickets` là một bản git clone riêng, và `.claude/skills/delivering-tickets` là link. Nếu chưa có trong `.gitignore`, installer sẽ in dòng `NOTE`. Thường nên ignore cả hai đường dẫn này. Chỉ commit chúng khi bạn chủ động muốn vendor skill vào repo.

## Cài global thủ công (từng bước)

Làm theo các bước dưới nếu bạn muốn xem kế hoạch trước khi cho script thay đổi máy.

### 1. Clone vào thư mục skill dùng chung

Codex và Copilot đọc skill ở `~/.agents/skills/`, nên clone thẳng vào đó. Thay `<tag>` bằng tag mới nhất ở trang [Releases](https://github.com/LuongCongThanh/delivery-ticket/releases).

macOS / Linux / Git Bash:

```bash
git clone --branch <tag> https://github.com/LuongCongThanh/delivery-ticket.git ~/.agents/skills/delivering-tickets
cd ~/.agents/skills/delivering-tickets
```

PowerShell:

```powershell
git clone --branch '<tag>' https://github.com/LuongCongThanh/delivery-ticket.git "$HOME\.agents\skills\delivering-tickets"
cd "$HOME\.agents\skills\delivering-tickets"
```

Tên thư mục phải là `delivering-tickets` (trùng `name` trong `SKILL.md`).

### 2. Lấy `dt`

Tải từ trang [Releases](https://github.com/LuongCongThanh/delivery-ticket/releases) file của máy bạn (`dt-<windows|linux|macos>-<x64|arm64>`, Windows có thêm `.exe`) cùng `SHA256SUMS`. Đối chiếu checksum, rồi đặt cả hai vào thư mục `bin/` của skill, đổi tên file thực thi thành `dt` (`dt.exe` trên Windows) và `chmod +x` trên macOS / Linux. Hoặc [build từ mã nguồn](rust/README.md#check-a-change).

### 3. Kiểm tra

```bash
bin/dt install --check        # PowerShell: .\bin\dt.exe install --check
```

Lệnh này tìm các agent trên `PATH` rồi in từng dòng:

| Dòng | Nghĩa |
| --- | --- |
| `SKILL OK <agent>` | agent đã thấy skill |
| `SKILL MISSING <agent>` | thiếu link, bước 4 sẽ tạo |
| `SKILL CONFLICT <agent>` | đã có thư mục cùng tên nhưng không phải skill này: dời nó đi rồi chạy lại |
| `COMPANION MISSING …` | thiếu companion skill, bước 4 sẽ cài |
| `DUPLICATE <agent>` | bộ `mattpocock/skills` được cài hai lần (dạng plugin và dạng thư mục skill): lệnh `companion --name` sẽ chọn bản khớp với tệp khóa |
| `AMBIGUOUS …` | cả Git lẫn `npx skills` đang quản lý bộ này: gỡ một bên rồi chạy lại |

Exit code 1 khi còn thứ gì thiếu.

### 4. Xem kế hoạch rồi áp dụng

```bash
bin/dt install           # chỉ in: sẽ link gì, sẽ chạy lệnh gì
bin/dt install --apply   # làm thật
```

`--apply` làm hai việc:

- Với Claude Code: tạo link `~/.claude/skills/delivering-tickets` → thư mục clone (trên Windows là junction, không cần quyền admin).
- Cài hoặc cập nhật companion skill bằng Git: clone `mattpocock/skills` vào `~/.agents/companions/` rồi link các skill cần dùng. Nếu bạn đã cài bộ này bằng `npx skills`, lệnh giữ nguyên cách đó và cập nhật bằng npx. Muốn cài mới bằng npx (cần Node.js): thêm `--npx`.

Khởi động lại phiên agent sau khi cài, vì agent nạp skill lúc bắt đầu phiên.

### 5. Xác nhận

```bash
bin/dt install --check   # kiểm tra các liên kết và tên companion
```

## Kiểm tra cấu hình project và hook

Từ thư mục gốc project, dùng biến `dt` đã khai báo ở [phần kiểm tra ticket](#kiểm-tra-một-ticket). Lệnh scan đọc project và in kết quả. Sau khi đã có cấu hình, dùng `onboard --verify` để kiểm tra cấu hình và các đường dẫn.

```bash
"$dt" onboard --scan
"$dt" onboard --verify
"$dt" install-hooks --guards commit-msg,pre-commit,pre-push --agent-hooks claude
```

Lệnh cuối chỉ in kế hoạch. Bỏ `--agent-hooks claude` nếu project chỉ dùng Git hook. Thêm `--write` sau khi đã duyệt kế hoạch. Trong PowerShell, thay `"$dt"` đầu mỗi dòng bằng `& $dt`.

Git hook chạy qua `.delivery/hooks/dt.sh` với đúng phiên bản `dt` ghi trong `.delivery/hooks/dt.lock`. Commit cả thư mục này. Mỗi người clone project chạy một lần lệnh dưới đây, không cần cài skill hay agent:

```bash
sh .delivery/hooks/dt.sh setup
```

Chi tiết ở [hook-templates/HOOKS.md](hook-templates/HOOKS.md).

### Project đã cấu hình với bản Node.js cũ

Ticket đang làm dở, `state.json` và `delivery.config.json` dùng tiếp được. Cần đổi hai thứ:

1. **Lệnh trong `delivery.config.json`**: `node {skill}/…/<tên>.mjs …` thành `{dt} <tên> …`. `start-run` và `<skill>/bin/dt onboard --verify` in từng dòng phải đổi kèm lệnh thay thế.
2. **Hook**: hook `.mjs` cũ trong project vẫn chạy nếu máy có Node.js. Chuyển sang `dt` bằng `<skill>/bin/dt install-hooks --upgrade --write`, rồi xoá các file cũ được nêu ở dòng `NOTE` và commit. Nếu project từng sửa tay hook cũ, chuyển phần sửa đó vào config trước khi xoá.

## Cập nhật

Dùng cú pháp gọi skill của agent với `--update` thay cho mã ticket. Bạn cũng có thể cập nhật từ terminal.

```bash
~/.agents/skills/delivering-tickets/bin/dt update --check   # chỉ xem có bản mới không (exit code 1 khi có)
~/.agents/skills/delivering-tickets/bin/dt update           # cập nhật
```

```powershell
& "$HOME\.agents\skills\delivering-tickets\bin\dt.exe" update
```

Lệnh cập nhật lấy bản phát hành của skill và `dt`. Một commit mới trên `main` có thể chưa có trong bản phát hành. Bộ companion được quản lý riêng và từng `SKILL.md` được đối chiếu với [tệp khóa](config/companions.lock.json) khi sử dụng. Chạy xong, khởi động lại phiên agent.

- **Nhiều repo, nhiều máy**: bản global dùng chung cho mọi project, nên mỗi máy chỉ cần chạy một lần. Project nào cài skill riêng thì chạy thêm ở thư mục gốc project: `.agents/skills/delivering-tickets/bin/dt update --project`.
- **Bản cài cũ chưa có lệnh `update`**: chạy lại lệnh cài một dòng ở trên, một lần.
- **Thư mục skill có thay đổi chưa commit, commit chưa push, hoặc đang ở branch phát triển**: lệnh dừng và không đổi gì. Nếu không tải được hoặc sai checksum, bản cũ cũng giữ nguyên.
- **Hook của từng project** giữ phiên bản đã ghi. Khi project đó dùng bản cũ hơn, lệnh in sẵn câu lệnh nâng cấp (`install-hooks --upgrade --write`) để bạn tự chạy.

### Quay về bản cũ

Chạy lệnh cài một dòng với `DT_REF` là tag cần dùng:

```bash
curl -fsSL https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.sh | DT_REF=<tag> bash
```

```powershell
$env:DT_REF = '<tag>'; irm https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.ps1 | iex; $env:DT_REF = ''
```

## Gỡ cài đặt

macOS / Linux / Git Bash:

```bash
rm ~/.claude/skills/delivering-tickets      # chỉ xoá link
rm -rf ~/.agents/skills/delivering-tickets  # xoá skill
```

PowerShell:

```powershell
(Get-Item "$HOME\.claude\skills\delivering-tickets").Delete()   # chỉ xoá junction, không đụng nội dung
Remove-Item -Recurse -Force "$HOME\.agents\skills\delivering-tickets"
```

Nếu đã cài cho một project, xoá `<project>/.claude/skills/delivering-tickets` (link) và `<project>/.agents/skills/delivering-tickets` theo cách tương tự.

Companion skill cài bằng Git: xoá các link trỏ vào `~/.agents/companions/` trong `~/.claude/skills/` và `~/.agents/skills/`, rồi xoá thư mục đó. Cài bằng `npx skills` thì gỡ bằng `npx skills remove`. Cache của hook nằm ở `~/.cache/delivering-tickets/`. File trong project (`delivery.config.json`, `.delivery/`, hook đã copy) giữ nguyên; xoá tay nếu không dùng nữa.

## Gặp sự cố

- **`AGENTS on this machine: none found on PATH`**: chưa có `claude`, `codex` hay `copilot` trên `PATH`. Cài agent hoặc thêm vào `PATH`, rồi chạy lại.
- **Agent không thấy skill**: chạy `--check`; nếu đã `OK` thì khởi động lại phiên agent.
- **`SKILL CONFLICT`**: `~/.claude/skills/delivering-tickets` hoặc `~/.agents/skills/delivering-tickets` đã có thứ khác. Đổi tên nó rồi chạy lại `--apply`.
- **Thử cài vào một home khác** (không đụng máy thật): đặt biến môi trường `DT_HOME=<thư mục>` trước khi chạy installer hoặc `dt install`.
- **`cannot find the latest release …`**: mất mạng, hoặc repo private mà `gh` chưa đăng nhập.
- **`cannot download release …`**: chưa có bản phát hành cho phiên bản này, mất mạng, hoặc repo private mà `gh` chưa đăng nhập. Cài [Rust](https://rustup.rs) để installer tự build.
- **`dt … is not set up on this machine`** khi commit: chạy `sh .delivery/hooks/dt.sh setup`.
