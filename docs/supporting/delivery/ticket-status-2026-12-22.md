# Tình trạng ticket storefront — 2026-12-22

> **Tài liệu bổ trợ**: ảnh chụp tình trạng tại ngày ghi, không phải luật. Trạng thái hiện hành luôn lấy từ frontmatter ticket và [chỉ mục plan](../plan/README.md).

## 1. Tóm tắt

- Đóng 4 ticket đã merge: 49, 60, 79, 80 ([#257](https://github.com/LuongCongThanh/store/pull/257), merge 2026-12-22).
- Không còn ticket `ready-for-agent`. Năm ticket `todo` không bị chặn (58, 61, 62, 63, 83) có spec đủ tiêu chí nghiệm thu; lỗi mô tả trong spec vẫn còn trong code. Các ticket này chờ người duyệt sang `ready-for-agent`.
- Các ticket còn lại chờ be-demo, model vest hoặc chưa có spec chi tiết.

## 2. Ticket đã đóng

| #   | Ticket                                                                                            | PR                                                       | Ngày merge |
| --- | ------------------------------------------------------------------------------------------------- | -------------------------------------------------------- | ---------- |
| 49  | [Nghiệm thu catalog SSR trên API thật](../plan/tasks/done/49-catalog-real-api-acceptance/spec.md) | [#252](https://github.com/LuongCongThanh/store/pull/252) | 2026-12-20 |
| 60  | [Module kết quả danh sách catalog](../plan/tasks/done/60-catalog-listing-results/spec.md)         | [#251](https://github.com/LuongCongThanh/store/pull/251) | 2026-12-20 |
| 79  | [Chuẩn hoá ADR và sửa tài liệu lệch code](../plan/tasks/done/79-docs-normalization/spec.md)       | [#245](https://github.com/LuongCongThanh/store/pull/245) | 2026-12-07 |
| 80  | [`agent-run` đọc và ghi Ticket một file](../plan/tasks/done/80-agent-run-one-file-ticket/spec.md) | [#246](https://github.com/LuongCongThanh/store/pull/246) | 2026-12-07 |

PR đóng ticket (#257) đặt `status: done`, chuyển thư mục sang `tasks/done/`, điền ngày merge trong report, chuyển dòng trong chỉ mục và sửa link tương đối giữa 49 với 51 và 83. CI xanh trước khi merge.

**Lưu ý ticket 49.** Đóng theo quy tắc "PR đã merge", nhưng [report](../plan/tasks/done/49-catalog-real-api-acceptance/report.md) ghi chưa nghiệm thu đủ:

- AC05 lỗi: trang `en` hiện tên danh mục tiếng Việt. Theo dõi ở ticket 83.
- AC01, AC03, AC04, AC06 thiếu bằng chứng vì kho ảnh trả 503, chưa kích hoạt được sản phẩm thử.
- Muốn nghiệm thu lại các AC này cần một ticket mới.

## 3. Ticket sẵn sàng để duyệt

Kiểm trên `dev` ngày 2026-12-22: lỗi mô tả trong spec vẫn còn. Năm ticket đụng năm vùng code khác nhau, không chồng file, nên có thể chạy song song (mỗi ticket một worktree và một PR).

| #   | Ticket                                                                                         | Module / vùng code                                                                      | Bằng chứng lỗi còn                                                            |
| --- | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| 58  | [Test abort của backend client](../plan/tasks/done/58-flaky-backend-client-abort-test/spec.md) | `src/shared/api/backend-client`                                                         | Handler `new Promise<never>` ở `backend-client.test.ts:199`                   |
| 61  | [Thông báo mutation theo i18n](../plan/tasks/done/61-mutation-toast-i18n/spec.md)              | Hook `_lib/queries/` của `account`, `orders`, `checkout`; `src/lang/vi`, `src/lang/en`  | 14 chuỗi tiếng Việt ghi cứng trong 7 hook, thêm 1 chuỗi ở `useReservation.ts` |
| 62  | [JSON-LD tìm kiếm trỏ tới `/search`](../plan/tasks/done/62-json-ld-search-target/spec.md)      | `(shop)/layout.tsx`                                                                     | `target` vẫn là `/products?q=`; repo đã có `NEXT_PUBLIC_SITE_URL`             |
| 63  | [Test git bỏ biến `GIT_*` của hook](../plan/tasks/done/63-git-tests-ignore-hook-env/spec.md)   | `scripts/agent-run/`, `.claude/hooks/` (tooling, không đụng code app)                   | Lệnh `git` dựng repo tạm vẫn nhận env của tiến trình cha                      |
| 83  | [Tên danh mục theo ngôn ngữ](../plan/tasks/done/83-category-english-names/spec.md)             | `products/_lib/api/catalog.mapper.ts`, breadcrumb và trạng thái không tìm thấy danh mục | Ngoài contract sinh tự động, chưa code nào dùng `nameEn`                      |

Thứ tự đề xuất: 62 và 58 (nhỏ, rủi ro thấp) → 63 → 61 → 83. Phase 0 (58, 61, 62, 63) xong trước khi bắt đầu ticket Feature, theo quyết định ngày 2026-12-01 của workspace.

## 4. Ticket chưa làm được

| #      | Ticket                                                                              | Module                  | Đang chờ                                          |
| ------ | ----------------------------------------------------------------------------------- | ----------------------- | ------------------------------------------------- |
| 50     | [Auth và session](../plan/tasks/todo/50-auth-session-real-api/spec.md)              | `(auth)`                | be-demo task 98, 99, 100                          |
| 81, 82 | Đăng ký bằng Link kích hoạt, Đổi mật khẩu                                           | `(auth)`, `account`     | 50; be-demo task 96 (81) và 100 (82)              |
| 51     | [Giỏ hàng server](../plan/tasks/todo/51-server-cart/spec.md)                        | `cart`                  | 50; be-demo task 66 phát hành contract            |
| 52     | [Đặt đơn COD](../plan/tasks/todo/52-cod-checkout-real-api/spec.md)                  | `checkout`              | 51                                                |
| 53     | [Lịch sử đơn](../plan/tasks/todo/53-order-history-cancel/spec.md)                   | `orders`                | 52; be-demo task 30                               |
| 70     | [Form tư vấn may đo](../plan/tasks/todo/70-tailoring-consultation-form/spec.md)     | `home`                  | Endpoint be-demo                                  |
| 71, 75 | Người mẫu 3D trang chủ, Trình thiết kế 3D đợt 1                                     | `home`, `products` (3D) | Model vest                                        |
| 78     | [Ngân sách KTX2](../plan/tasks/todo/78-ktx2-size-budget/spec.md)                    | Asset 3D                | KTX-Software                                      |
| 06     | [Vòng đời trả hàng](../plan/tasks/todo/06-order-return-lifecycle/spec.md)           | `orders`                | Phase 4; spec viết lại trước khi Phase bắt đầu    |
| 57     | [Nâng dependency major](../plan/tasks/todo/57-major-dependency-upgrades/spec.md)    | Toàn repo               | Không xếp phase                                   |
| 77     | [Scene vải đầu trang danh sách](../plan/tasks/todo/77-listing-scroll-scene/spec.md) | `products` (3D)         | Không blocker; làm độc lập trong nhánh 3D atelier |

## 5. Việc tiếp theo

1. Người duyệt chọn ticket trong mục 3 và chuyển sang `ready-for-agent`.
2. Agent giao từng ticket bằng `storefront-delivery-ticket <KEY>`, mỗi ticket một PR vào `dev`; merge sau khi CI xanh và người duyệt đồng ý.
3. Sau mỗi merge, đóng ticket bằng một PR docs nhỏ theo [tracker](../../agents/issue-tracker.md#đóng-ticket-sau-khi-merge).

## 6. Quyết định ngày 2026-12-23

- Người duyệt chuyển 58, 61, 62, 63 và 83 sang `ready-for-agent`.
- Thứ tự giao: 58 trước, vì test chập chờn của ticket này làm đỏ job `Unit coverage` của chính PR báo cáo này (#258). 62 và 63 chạy song song với 58, mỗi ticket một worktree. 61 làm sau khi ba ticket trên merge, rồi đến 83.
- Tạo [ticket 84](../plan/tasks/todo/84-catalog-real-api-reacceptance/spec.md) để nghiệm thu lại AC01, AC03, AC04, AC06 của ticket 49. Ticket để `todo` đến khi kho ảnh be-demo hết trả 503.
- 77 và 57 giữ `todo`: 77 chờ Phase 0 xong; 57 chờ chuỗi auth/cart (50 → 53) bắt đầu.
