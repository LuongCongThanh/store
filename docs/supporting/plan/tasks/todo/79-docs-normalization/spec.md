---
status: review
blocked-by: []
pr: 245
kind: docs
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 79: Chuẩn hoá ADR và sửa tài liệu chính thống lệch với code

Branch: `docs/79-docs-normalization`

Cross-repo blocked by: — (khuôn ADR ở workspace#07; merge theo thứ tự nào cũng được)

Nguồn: rà soát tài liệu bốn repo ngày 07/12/2026. Ticket cùng đợt: workspace#07, be-demo#85, cms#11.

## Problem Statement

File gốc và tài liệu chính thống chỉ agent tới chỗ không còn tồn tại:

- `CONTRIBUTING.md:21` bảo đặt "domain code in `modules`", nhưng ADR 0003 đã bỏ `src/modules`.
- `DESIGN.md:26`, `AGENTS.md:7` và `.claude/rules/apps/project-structure.md:10` trỏ tới `(shop)/_lib`, thư mục không tồn tại. Theo ngoại lệ ngày 2026-12-03 của ADR 0003, header và navigation nằm trong `src/shared`.
- `DESIGN.md:46` và ADR 0008:12 viết 3D như đã có ở PDP và trang nội dung. Thực tế gate vẫn chỉ ở `home/_lib`, PDP còn click-to-load, trang nội dung chưa có (Ticket 75, 77).

Những chỗ khác:

- `CONTRIBUTING.md` viết tiếng Anh, và dòng 16 liệt kê thiếu job CI.
- `traceability.md` chưa có scenario cho ADR 0009.
- `code-conventions.md` chỉ là bảng trỏ sang `.claude/rules/`, nhưng ngoại lệ này chưa ghi ở "Khác biệt của repo này"; thứ tự quyết định của nó cũng thiếu ADR.
- `api-integration.md:43` liệt kê thiếu module dùng `legacy/http.ts`.
- `strategy.md:58` liệt kê thiếu job CI.
- Heading ADR không đều. Frontmatter đã có `status`, nhưng chưa theo khuôn chung.

## Solution

1. ADR 0001–0009 theo khuôn ADR trong `docs/agents/docs-structure.md` (workspace#07). Giữ `status` hiện có, thêm `date`, `implementation`, `superseded-by`, `supersedes`. Đổi heading. Giữ nguyên lời văn và các ghi chú "(Replaced by …)" hiện có.
   - ADR 0006: ghi chú tại Hệ quả đầu tiên rằng ADR 0008 đã thay ý này.
   - ADR 0008: `implementation: partial`, thêm `## Trạng thái triển khai` trỏ tới Ticket 75 và 77.
2. Sửa `CONTRIBUTING.md`, `DESIGN.md`, `AGENTS.md`, `.claude/rules/apps/project-structure.md` cho khớp cây `src/` hiện tại. Dịch `CONTRIBUTING.md` sang tiếng Việt và bổ sung job CI theo `ci.yml`.
3. `DESIGN.md:46`: tách phần 3D đã có và phần đã quyết định nhưng chưa làm.
4. `traceability.md`: thêm các dòng SF-3D cho ADR 0009 (Lenis tắt khi reduced motion, PDP và checkout cuộn thường, dọn ScrollTrigger khi đổi route), đánh dấu chưa có test nếu chưa có.
5. `docs/README.md` "Khác biệt của repo này": ghi rằng luật code chi tiết nằm ở `.claude/rules/`; thêm ADR vào thứ tự quyết định của `code-conventions.md`.
6. Sửa `api-integration.md:43`, `strategy.md:58`, `AGENTS.md:14,75`; sửa ngày kiểm `DESIGN.md:3`.

## Acceptance Criteria

- [x] Không còn tài liệu chính thống hay file gốc nào trỏ tới `src/modules` hoặc `(shop)/_lib`.
- [x] Mọi ADR có frontmatter đủ trường và heading đúng khuôn; lời văn quyết định không đổi.
- [x] `CONTRIBUTING.md` bằng tiếng Việt; danh sách job khớp `.github/workflows/ci.yml`.
- [x] `pnpm docs:check` và `pnpm format:check` qua.

## Out of Scope

- Không sửa code, không viết test cho ADR 0009 (chỉ ghi vào traceability).
- Không viết tài liệu mới cho route, i18n, PWA.
