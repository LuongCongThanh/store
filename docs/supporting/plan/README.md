# Chỉ mục kế hoạch và ticket

> **Tài liệu bổ trợ**: chỉ tham khảo, không phải luật. Luật ở [tài liệu chính thống](../../README.md).

Thư mục `docs/supporting/plan/` giữ hồ sơ ticket theo tình trạng và bản đồ Initiative. Trạng thái và dependency lấy từ frontmatter của `spec.md` (Ticket kiểu thư mục) hoặc của file `NN-slug.md` (Ticket một file, ADR 0008 của workspace); README này chỉ điều hướng. `pnpm docs:check` báo lỗi khi một ticket không có link ở đây hoặc khi `status` không khớp thư mục (`done/` chỉ chứa `done`, `todo/` không chứa `done`).

## Cấu trúc thư mục

```text
docs/supporting/plan/
├── README.md
├── initiatives/
│   └── atelier-home-3d/map.md   # bản đồ Initiative trang chủ và 3D atelier
└── tasks/
    ├── todo/       # ticket chưa xong, kể cả `review`
    ├── done/       # ticket đã merge và hồ sơ Wayfinder đã chốt
    └── wontfix/    # ticket đã quyết định không làm
```

## todo: chưa hoàn tất

Runner chỉ chọn ticket có `status: ready-for-agent`, không thuộc Wayfinder và có mọi `blocked-by` đã `done`. Chỉ người chuyển ticket từ `todo` sang `ready-for-agent`.

| #   | Ticket                                                                                                              | Trạng thái        | Phụ thuộc                                                                                                                                                                              |
| --- | ------------------------------------------------------------------------------------------------------------------- | ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 06  | [Vòng đời trả hàng toàn đơn](tasks/todo/06-order-return-lifecycle/spec.md)                                          | `todo`            | —                                                                                                                                                                                      |
| 50  | [Auth và session qua API thật](tasks/todo/50-auth-session-real-api/spec.md)                                         | `todo`            | [54](tasks/done/54-api-client-foundation/spec.md), [55](tasks/done/55-mock-boundary-real-backend-e2e/spec.md), be-demo task 98, 99, 100, [86](tasks/todo/86-api-contract-bump/spec.md) |
| 51  | [Giỏ hàng server và Add to Cart](tasks/todo/51-server-cart/spec.md)                                                 | `todo`            | [50](tasks/todo/50-auth-session-real-api/spec.md), [86](tasks/todo/86-api-contract-bump/spec.md)                                                                                       |
| 52  | [Tính thử và đặt đơn COD qua API thật](tasks/todo/52-cod-checkout-real-api/spec.md)                                 | `todo`            | [51](tasks/todo/51-server-cart/spec.md), be-demo `GET /provinces` (chưa có ticket)                                                                                                     |
| 53  | [Lịch sử đơn và huỷ đơn của Khách hàng](tasks/todo/53-order-history-cancel/spec.md)                                 | `todo`            | [50](tasks/todo/50-auth-session-real-api/spec.md), [86](tasks/todo/86-api-contract-bump/spec.md)                                                                                       |
| 57  | [Nâng các dependency major](tasks/todo/57-major-dependency-upgrades/spec.md)                                        | `ready-for-agent` | —                                                                                                                                                                                      |
| 61  | [Thông báo kết quả của mutation theo i18n](tasks/todo/61-mutation-toast-i18n/spec.md)                               | `review`          | [59](tasks/done/59-shop-route-structure/spec.md)                                                                                                                                       |
| 70  | [Form "Yêu cầu tư vấn may đo" trên trang chủ](tasks/todo/70-tailoring-consultation-form/spec.md)                    | `todo`            | [67](tasks/done/67-atelier-home-dom/spec.md), endpoint be-demo                                                                                                                         |
| 71  | [Người mẫu 3D mặc Bộ vest ở phần mở màn trang chủ](tasks/todo/71-home-3d-model-figure/spec.md)                      | `todo`            | [69](tasks/done/69-home-scroll-fabric-scene/spec.md), [73](tasks/done/73-pdp-3d-viewer-prototype/spec.md), [74](tasks/done/74-vest-asset-brief/spec.md), model vest                    |
| 75  | [Trình thiết kế 3D đợt 1 (vải, màu và Kiểu vest) trên trang chi tiết](tasks/todo/75-pdp-3d-designer-fabric/spec.md) | `todo`            | [74](tasks/done/74-vest-asset-brief/spec.md), model vest                                                                                                                               |
| 77  | [Scene vải phía sau phần đầu trang danh sách](tasks/todo/77-listing-scroll-scene/spec.md)                           | `ready-for-agent` | —                                                                                                                                                                                      |
| 78  | [Đo dung lượng KTX2 và chốt ngân sách texture](tasks/todo/78-ktx2-size-budget/spec.md)                              | `todo`            | [74](tasks/done/74-vest-asset-brief/spec.md), KTX-Software                                                                                                                             |
| 81  | [Đăng ký bằng Link kích hoạt và một trang đặt mật khẩu](tasks/todo/81-register-activation-link.md)                  | `todo`            | [50](tasks/todo/50-auth-session-real-api/spec.md)                                                                                                                                      |
| 82  | [Đổi mật khẩu trong trang tài khoản](tasks/todo/82-change-password.md)                                              | `todo`            | [50](tasks/todo/50-auth-session-real-api/spec.md)                                                                                                                                      |
| 83  | [Tên danh mục theo ngôn ngữ storefront](tasks/todo/83-category-english-names/spec.md)                               | `ready-for-agent` | —                                                                                                                                                                                      |
| 84  | [Nghiệm thu lại catalog SSR khi kho ảnh hoạt động](tasks/todo/84-catalog-real-api-reacceptance/spec.md)             | `todo`            | kho ảnh be-demo (presign 503)                                                                                                                                                          |
| 85  | [E2E tìm kiếm ổn định khi dev server biên dịch nguội](tasks/todo/85-search-e2e-cold-start-flake/spec.md)            | `ready-for-agent` | —                                                                                                                                                                                      |
| 86  | [Nâng API Contract lên `openapi-v0.22.2`](tasks/todo/86-api-contract-bump/spec.md)                                  | `ready-for-agent` | —                                                                                                                                                                                      |
| 87  | [Bật lại job CI production-browser](tasks/todo/87-resume-production-browser-ci/spec.md)                             | `todo`            | —                                                                                                                                                                                      |

## done: đã hoàn tất

### Ticket triển khai

Với ticket triển khai, `done` nghĩa là PR đã merge. Giữ nguyên artifact đi kèm để tra phạm vi, kết quả và bằng chứng kiểm tra.

| #   | Ticket                                                                                                                        |
| --- | ----------------------------------------------------------------------------------------------------------------------------- |
| 01  | [Breadcrumb danh mục theo chuỗi cha–con](tasks/done/01-category-breadcrumb-trail/spec.md)                                     |
| 02  | [Định dạng ngày đơn hàng theo locale](tasks/done/02-order-date-locale/spec.md)                                                |
| 03  | [Phân trang rút gọn có dấu "..." và `aria-current`](tasks/done/03-pagination-window/spec.md)                                  |
| 04  | [Nhãn trạng thái đơn hàng theo i18n](tasks/done/04-order-status-badge-i18n/spec.md)                                           |
| 05  | [Xóa hằng số chết trong `app-config.ts`](tasks/done/05-remove-dead-app-config/spec.md)                                        |
| 22  | [Hợp đồng biến môi trường khớp với code và kiểm tra khi khởi động](tasks/done/22-env-contract/spec.md)                        |
| 23  | [Gỡ Sentry chưa được cấu hình](tasks/done/23-remove-sentry/spec.md)                                                           |
| 24  | [Xoá `tailwind.config.ts` không được Tailwind v4 đọc](tasks/done/24-remove-tailwind-config/spec.md)                           |
| 25  | [Git hook nhẹ, để build cho CI](tasks/done/25-git-hook-scope/spec.md)                                                         |
| 26  | [Pin phiên bản Node bằng `.nvmrc`](tasks/done/26-pin-node-version/spec.md)                                                    |
| 27  | [Gộp ESLint về một file và bỏ rule chạy trùng](tasks/done/27-eslint-single-config/spec.md)                                    |
| 28  | [Security header cơ bản và thu hẹp host ảnh trong `next.config.ts`](tasks/done/28-next-config-hardening/spec.md)              |
| 29  | [Cấu hình pnpm ở một chỗ và pin phiên bản dependency](tasks/done/29-pnpm-settings-and-pinning/spec.md)                        |
| 30  | [Một phạm vi Prettier cho script, hook và CI](tasks/done/30-format-scope/spec.md)                                             |
| 31  | [Ghi commit nguồn cho các skill bên ngoài trong `skills-lock.json`](tasks/done/31-skills-lock-integrity/spec.md)              |
| 32  | [Đổi `middleware.ts` sang quy ước `proxy.ts` của Next 16](tasks/done/32-middleware-to-proxy/spec.md)                          |
| 33  | [Gỡ nhánh chặn `/admin` khỏi proxy](tasks/done/33-remove-admin-route-guard/spec.md)                                           |
| 34  | [Nền kiểm chứng và baseline có thể tái lập](tasks/done/34-storefront-verification-foundation/spec.md)                         |
| 35  | [Rule và convention hỗ trợ migration có giới hạn](tasks/done/35-storefront-migration-rules/spec.md)                           |
| 36  | [Shared components và cơ chế dùng chung](tasks/done/36-storefront-shared-migration/spec.md)                                   |
| 37  | [Providers và layouts giữ lifecycle](tasks/done/37-storefront-providers-layouts/spec.md)                                      |
| 38  | [Catalog thí điểm nguyên owner và wishlist composition](tasks/done/38-storefront-catalog-migration/spec.md)                   |
| 39  | [Integration Backend và generated contract chuyển đồng lượt](tasks/done/39-storefront-backend-integration/spec.md)            |
| 40  | [Auth và account theo public session boundary](tasks/done/40-storefront-auth-account-migration/spec.md)                       |
| 41  | [Cart và wishlist giữ persistence và merge](tasks/done/41-storefront-cart-wishlist-migration/spec.md)                         |
| 42  | [Orders và checkout giữ workflow và route contract](tasks/done/42-storefront-orders-checkout-migration/spec.md)               |
| 43  | [Home và phần triển khai còn lại trong route](tasks/done/43-storefront-home-route-migration/spec.md)                          |
| 44  | [Khóa migration và xóa ngoại lệ đã hết consumer](tasks/done/44-storefront-migration-cleanup/spec.md)                          |
| 45  | [SSR public reader và danh sách sản phẩm thí điểm](tasks/done/45-storefront-ssr-products/spec.md)                             |
| 46  | [SSR category và search theo URL hiện có](tasks/done/46-storefront-ssr-category-search/spec.md)                               |
| 47  | [SSR product detail và related products](tasks/done/47-storefront-ssr-product-detail/spec.md)                                 |
| 48  | [SSR phần catalog trên home và bàn giao trạng thái cuối](tasks/done/48-storefront-ssr-home/spec.md)                           |
| 49  | [Nghiệm thu catalog SSR trên API thật](tasks/done/49-catalog-real-api-acceptance/spec.md)                                     |
| 54  | [Nền client `/api/v1` cho browser và server](tasks/done/54-api-client-foundation/spec.md)                                     |
| 55  | [Ranh giới MSW và Playwright trên Backend thật](tasks/done/55-mock-boundary-real-backend-e2e/spec.md)                         |
| 56  | [Test tooling chạy được trên Windows](tasks/done/56-windows-tooling-tests/spec.md)                                            |
| 58  | [Test timeout và abort của backend client không chập chờn](tasks/done/58-flaky-backend-client-abort-test/spec.md)             |
| 59  | [Cấu trúc route shop: `_lib` theo route và một layout bảo vệ](tasks/done/59-shop-route-structure/spec.md)                     |
| 60  | [Một module kết quả danh sách catalog cho `/products` và `/categories/[slug]`](tasks/done/60-catalog-listing-results/spec.md) |
| 62  | [JSON-LD tìm kiếm của site trỏ tới `/search`](tasks/done/62-json-ld-search-target/spec.md)                                    |
| 63  | [Test tạo repo git tạm không bị biến `GIT_*` của hook làm lệch](tasks/done/63-git-tests-ignore-hook-env/spec.md)              |
| 64  | [Code màn hình đăng nhập nằm trong một `_lib` chung của `(auth)`](tasks/done/64-auth-route-group-lib/spec.md)                 |
| 65  | [Code gọi Backend đặt theo ai dùng](tasks/done/65-backend-code-shared-or-module/spec.md)                                      |
| 66  | [Một danh sách Endpoint, hàm gọi API về route sở hữu](tasks/done/66-endpoint-list-route-request-functions/spec.md)            |
| 67  | [Trang chủ atelier bằng HTML và ảnh](tasks/done/67-atelier-home-dom/spec.md)                                                  |
| 68  | [Spike scene 3D theo scroll trên trang chủ](tasks/done/68-home-scroll-scene-spike/spec.md)                                    |
| 69  | [Scene vải 3D theo scroll phía sau trang chủ](tasks/done/69-home-scroll-fabric-scene/spec.md)                                 |
| 72  | [Scene vải trang chủ không đè lên header và nội dung](tasks/done/72-home-scene-overlap/spec.md)                               |
| 73  | [Prototype Trình xem 3D trên trang chi tiết bằng model mẫu](tasks/done/73-pdp-3d-viewer-prototype/spec.md)                    |
| 74  | [Brief asset Bộ vest và đo model nén](tasks/done/74-vest-asset-brief/spec.md)                                                 |
| 76  | [Cache riêng cho file 3D trong service worker](tasks/done/76-3d-asset-cache/spec.md)                                          |
| 79  | [Chuẩn hoá ADR và sửa tài liệu chính thống lệch với code](tasks/done/79-docs-normalization/spec.md)                           |
| 80  | [`agent-run` đọc và ghi Ticket một file](tasks/done/80-agent-run-one-file-ticket/spec.md)                                     |

### Hồ sơ Wayfinder

Với Wayfinder, `done` nghĩa là đã ghi quyết định hoặc resolution; trạng thái này không tự khẳng định source đã triển khai. Các hồ sơ này không thuộc hàng đợi triển khai của runner.

| #   | Ticket                                                                                                                                         |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| 07  | [Đồng bộ workflow, cấu trúc và tài liệu storefront](tasks/done/07-workflow-structure-map/spec.md)                                              |
| 08  | [Đồng bộ cấu trúc hiện tại và các gate kiểm tra](tasks/done/08-workflow-structure-cleanup/spec.md)                                             |
| 09  | [Kiểm kê độ lệch convention sau khi tách repository](tasks/done/09-convention-audit/spec.md)                                                   |
| 10  | [Ranh giới feature và các lớp service có còn cần thiết?](tasks/done/10-source-boundaries/spec.md)                                              |
| 11  | [Workflow runner, task tracker và CI đã nhất quán khi tiếp tục công việc chưa?](tasks/done/11-runner-workflow/spec.md)                         |
| 12  | [Tài liệu nào là nguồn chuẩn và phần nào có thể gộp hoặc xóa?](tasks/done/12-documentation-ownership/spec.md)                                  |
| 13  | [Provider cấp app nên được mount ở layout nào?](tasks/done/13-provider-ownership/spec.md)                                                      |
| 14  | [Mã và cấu hình legacy nào còn cản trở hoàn tất rebuild?](tasks/done/14-rebuild-source-audit/spec.md)                                          |
| 15  | [Cần cổng kiểm tra nào để docs không lệch code và workflow lần nữa?](tasks/done/15-docs-quality-gate/spec.md)                                  |
| 16  | [Lập đường chuyển Storefront sang module nghiệp vụ và tên dễ hiểu](tasks/done/16-storefront-refactor-map/spec.md)                              |
| 17  | [Mỗi file hiện tại sẽ chuyển về đâu và còn consumer nào cần giữ?](tasks/done/17-storefront-migration-inventory/spec.md)                        |
| 18  | [Module nào được dùng phần công khai nào của module khác?](tasks/done/18-storefront-module-boundaries/spec.md)                                 |
| 19  | [Di chuyển provider và SDK thế nào để giữ đúng session, cache và server/client?](tasks/done/19-storefront-runtime-boundaries/spec.md)          |
| 20  | [Cần giữ hoặc bổ sung bằng chứng nào để xác nhận refactor không đổi hành vi?](tasks/done/20-storefront-verification-policy/spec.md)            |
| 21  | [Chia các đợt triển khai và blocker thế nào để mỗi đợt có thể build và kiểm tra độc lập?](tasks/done/21-storefront-delivery-breakdown/spec.md) |

Ticket 16–21 là bản đồ migration sang module nghiệp vụ (ADR 0001), đã triển khai ở ticket 34–48. ADR 0003 sau đó thay vị trí code màn hình và domain; các hồ sơ này chỉ còn giá trị lịch sử. Tài liệu bàn giao migration: [Backlog đã chốt](tasks/done/21-storefront-delivery-breakdown/delivery.md), [handoff](tasks/done/21-storefront-delivery-breakdown/handoff.md).

## wontfix: không thực hiện

Hiện chưa có ticket. Chỉ chuyển ticket vào đây khi đã ghi rõ quyết định không thực hiện và lý do trong hồ sơ; ticket chưa làm rõ hoặc đang bị chặn vẫn thuộc `todo/`.

## Thứ tự thực hiện

Cập nhật ngày 2026-12-23; chỉ liệt kê việc chưa xong. Thứ tự giữa các repo, các đợt (wave) và điểm chờ repo khác nằm ở mục "Execution plan" của `docs/business-implementation/roadmap.md` trong workspace. Agent chạy song song tối đa năm worktree.

1. **Phase 0 (Foundation), phần còn lại:** [61 Thông báo mutation theo i18n](tasks/todo/61-mutation-toast-i18n/spec.md). Theo quyết định ngày 2026-12-01 của workspace, Phase 0 xong trước khi bắt đầu ticket Feature.
2. **Sau Phase 0:** [83 Tên danh mục theo ngôn ngữ](tasks/todo/83-category-english-names/spec.md) (đã `ready-for-agent`); [84 Nghiệm thu lại catalog SSR](tasks/todo/84-catalog-real-api-reacceptance/spec.md) khi kho ảnh be-demo hoạt động.
3. **Phase 2 (lần lượt):** [86 Nâng API Contract](tasks/todo/86-api-contract-bump/spec.md) → [50 Auth và session](tasks/todo/50-auth-session-real-api/spec.md) → [81 Đăng ký bằng Link kích hoạt](tasks/todo/81-register-activation-link.md) và [82 Đổi mật khẩu](tasks/todo/82-change-password.md), song song. Cũng sau 50: [51 Giỏ hàng server](tasks/todo/51-server-cart/spec.md) → [52 Đặt đơn COD](tasks/todo/52-cod-checkout-real-api/spec.md) (chờ thêm endpoint tỉnh/phường của be-demo); [53 Lịch sử và huỷ đơn](tasks/todo/53-order-history-cancel/spec.md) làm song song với 51. Theo ADR 0027 của be-demo, giỏ, đặt đơn và xem đơn chỉ dành cho Khách hàng đã đăng nhập. Mỗi spec ghi Contract Version tối thiểu phải pin trước khi chạy `pnpm gen:api`.
4. **Phase 4:** [06 Vòng đời trả hàng](tasks/todo/06-order-return-lifecycle/spec.md); ticket mới viết trước khi Phase bắt đầu.
5. **3D atelier:** model vest → [75 Trình thiết kế 3D đợt 1](tasks/todo/75-pdp-3d-designer-fabric/spec.md) và [71 Người mẫu 3D trang chủ](tasks/todo/71-home-3d-model-figure/spec.md); [77 Scene vải đầu trang danh sách](tasks/todo/77-listing-scroll-scene/spec.md) và [78 Ngân sách KTX2](tasks/todo/78-ktx2-size-budget/spec.md) làm độc lập; [70 Form tư vấn may đo](tasks/todo/70-tailoring-consultation-form/spec.md) chờ endpoint be-demo. Chi tiết ở [bản đồ 3D atelier](initiatives/atelier-home-3d/map.md).
6. **Không xếp phase:** [57 Nâng dependency major](tasks/todo/57-major-dependency-upgrades/spec.md); [85 E2E tìm kiếm khi biên dịch nguội](tasks/todo/85-search-e2e-cold-start-flake/spec.md).

## Quy tắc cập nhật

- Ticket mới đặt tại `tasks/todo/<NN>-<name>/spec.md`, trạng thái ban đầu `todo`, và thêm một dòng vào bảng todo.
- Đóng ticket sau khi PR đã merge: mở một PR docs nhỏ vào `dev` đặt `status: done`, `git mv` thư mục sang `tasks/done/`, điền ngày merge trong `report.md` và chuyển dòng sang bảng done. Một PR đóng có thể gộp nhiều ticket. Ticket quyết định bỏ chuyển sang `tasks/wontfix/` theo cùng cách.
- Giữ nguyên tên thư mục ticket và các artifact `spec.md`, `plan.md`, `report.md`, `metric.md`, `handoff.md` nếu có. Không đổi trạng thái chỉ vì đã có report.
- `blocked-by` giữ tên thư mục ticket, không thêm `todo/`, `done/` hay `wontfix/`. Runner đọc cả ba nhóm để đối chiếu dependency, chỉ chọn ticket trong `todo/` để triển khai.
- Schema và vòng đời chi tiết theo [Tracker](../../agents/issue-tracker.md); vận hành runner theo [Runner](../../agents/runner.md).
