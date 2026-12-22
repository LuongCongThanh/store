# 49-catalog-real-api-acceptance: Plan

Spec: [49-catalog-real-api-acceptance-spec.md](49-catalog-real-api-acceptance-spec.md) (decisions and questions: spec section 5). Mode: full.

## 0. Slices

| Slice | AC                                             | Main files                                                                 | Unit / component tests     | E2E                               | Depends on |
| ----- | ---------------------------------------------- | -------------------------------------------------------------------------- | -------------------------- | --------------------------------- | ---------- |
| S1    | AC01, AC02, AC03, AC04, AC05, AC06, AC07, AC08 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Vitest catalog và tài liệu | Playwright production và kiểm tay | —          |

## 1. Changes per AC

| AC   | Files (new / changed)                                                      | Change                                                                                          | Strings / locale keys | Loading / error / empty |
| ---- | -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- | --------------------- | ----------------------- |
| AC01 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Chỉ active thuộc nhánh công khai xuất hiện, slug ẩn trả 404 hoặc vắng mặt                       | —                     | Ghi lỗi thực tế         |
| AC02 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Đúng thứ tự 5 sản phẩm mới nhất và phân biệt nội dung tĩnh                                      | —                     | Ghi lỗi thực tế         |
| AC03 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Cha gồm con và cháu, lọc size/màu, sort, tìm không dấu và trang khớp URL sau reload             | —                     | Ghi lỗi thực tế         |
| AC04 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Chọn biến thể đổi ảnh, giá khuyến mãi đang hiệu lực, breadcrumb đúng và liên quan cùng danh mục | —                     | Ghi lỗi thực tế         |
| AC05 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Bản Anh hiển thị đúng, thiếu bản dịch dùng Việt                                                 | —                     | Ghi lỗi thực tế         |
| AC06 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Đo độ trễ từng route sau đổi giá, ẩn nhánh, lưu trữ, ghi ticket nếu quá hạn                     | —                     | Ghi lỗi thực tế         |
| AC07 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Nút thêm giỏ vẫn disabled khi chọn đủ size và màu                                               | —                     | Ghi lỗi thực tế         |
| AC08 | `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/report.md` | Ghi lệnh, môi trường, phiên bản, kết quả và mục chưa kiểm, kiểm tra liên kết                    | —                     | Ghi lỗi thực tế         |

Phạm vi bổ sung của AC08 cho tracker và cấu hình đã duyệt

- `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/spec.md`
- `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/plan.md`
- `docs/supporting/plan/tasks/done/49-catalog-real-api-acceptance/metric.md`
- `docs/supporting/plan/README.md`
- `docs/supporting/plan/tasks/todo/83-category-english-names/spec.md`
- `AGENTS.md`
- `CLAUDE.md`
- `.github/copilot-instructions.md`
- `delivery.config.json`, `.prettierignore`
- `docs/supporting/delivery/onboarding.md`

## 2. Tests per AC

Test design: `.delivery/49-catalog-real-api-acceptance/test-design.json`.

| AC   | Unit / component (file: case)                                                     | E2E (TC: case)                                 | Visual | Real API |
| ---- | --------------------------------------------------------------------------------- | ---------------------------------------------- | ------ | -------- |
| AC01 | `prefetchCatalog.test.ts` 404 thành null                                          | —                                              | —      | —        |
| AC02 | `prefetchHome.test.ts` năm sản phẩm mới nhất                                      | —                                              | —      | —        |
| AC03 | `prefetchCatalog.test.ts` lọc theo slug và URL                                    | —                                              | —      | —        |
| AC04 | `catalog.mapper.test.ts` giá hiệu lực, `useVariantSelection.test.ts` ảnh theo màu | —                                              | —      | —        |
| AC05 | `catalog.mapper.test.ts` giữ tên khi ánh xạ cây                                   | —                                              | —      | —        |
| AC06 | `prefetchCatalog.test.ts` mỗi request dùng cache riêng                            | —                                              | —      | —        |
| AC07 | `useVariantSelection.test.ts` chọn đủ hai trục                                    | `e2e/pdp.spec.ts` vẫn tắt sau chọn size và màu | —      | —        |
| AC08 | `scripts/check-docs.test.ts` kiểm tra tracker                                     | —                                              | —      | —        |

## 3. Test data (capability `real-api`)

Lớp tự động real-api của CLI đang tắt. Các test có sẵn chỉ bổ trợ và không chứng minh kết quả trên dữ liệu thật. Các ca nghiệm thu thủ công dưới đây là bắt buộc.

- TC-CAT-001 (AC01) — Chỉ active thuộc nhánh công khai xuất hiện, slug ẩn trả 404 hoặc vắng mặt.
- TC-CAT-002 (AC02) — Đúng thứ tự 5 sản phẩm mới nhất và phân biệt nội dung tĩnh.
- TC-CAT-003 (AC03) — Cha gồm con và cháu, lọc size/màu, sort, tìm không dấu và trang khớp URL sau reload.
- TC-CAT-004 (AC04) — Chọn biến thể đổi ảnh, giá khuyến mãi đang hiệu lực, breadcrumb đúng và liên quan cùng danh mục.
- TC-CAT-005 (AC05) — Bản Anh hiển thị đúng, thiếu bản dịch dùng Việt.
- TC-CAT-006 (AC06) — Đo độ trễ từng route sau đổi giá, ẩn nhánh, lưu trữ, ghi ticket nếu quá hạn.
- TC-CAT-007 (AC07) — Nút thêm giỏ vẫn disabled khi chọn đủ size và màu.
- TC-CAT-008 (AC08) — Ghi lệnh, môi trường, phiên bản, kết quả và mục chưa kiểm, kiểm tra liên kết.

Kiểm thủ công với Playwright trên production trỏ backend local tại `http://localhost:8080` sau `pnpm build`. Chuẩn bị cây ba cấp, hai ngôn ngữ, sản phẩm nhiều màu và kích cỡ, giá ưu đãi đang chạy, đủ dữ liệu phân trang. Đối chiếu trạng thái trước khi ẩn và sau khi lưu trữ.

## 4. Shared-environment writes (approved at G1)

Chỉ tạo và cập nhật dữ liệu riêng của ticket qua Admin API local trên cổng 8080 khi dịch vụ hoạt động. Không sửa dữ liệu có sẵn.

## 5. External requests

Ghi mã yêu cầu HTTP 500 cùng bước tái hiện nếu lỗi vẫn còn. Không đánh dấu đạt cho phần bị chặn.

## 6. Test → evidence map

`.delivery/49-catalog-real-api-acceptance/evidence-map.json` liên kết từng ca với dòng báo cáo tương ứng. Kiểm tra `pnpm docs:check` và `dt onboard --verify` cho tài liệu và cấu hình.

Giữ nguyên định dạng tệp trạng thái và biên bản kiểm tra do dt sinh trong `.prettierignore` để bảo toàn mã kiểm tra nội dung.
