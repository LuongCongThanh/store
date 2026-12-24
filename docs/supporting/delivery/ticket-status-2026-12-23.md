# Tình trạng ticket storefront — 2026-12-23

> **Tài liệu bổ trợ**: ảnh chụp tình trạng tại ngày ghi, không phải luật. Trạng thái hiện hành luôn lấy từ frontmatter ticket và [chỉ mục plan](../plan/README.md). Ảnh chụp trước: [2026-12-22](ticket-status-2026-12-22.md).

## 1. Tóm tắt

- Đóng 3 ticket Phase 0 đã merge: 58, 62, 63 (merge 2026-12-23). Phase 0 chỉ còn 61.
- Hai ticket `ready-for-agent`: 61 và 83.
- Mọi task be-demo mà Phase 2 chờ (30, 66, 96, 98, 99, 100) đã `done` và có trong Contract Version. Ticket Phase 2 không còn bị chặn từ be-demo, nhưng phải nâng Contract Version đang pin (`openapi-v0.9.0`) và vẫn chờ người duyệt sang `ready-for-agent`.
- Thêm ticket 85 (`todo`) cho E2E tìm kiếm chập chờn khi dev server biên dịch nguội.

## 2. Ticket đã đóng

| #   | Ticket                                                                                         | PR                                                       | Ngày merge |
| --- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------- | ---------- |
| 58  | [Test abort của backend client](../plan/tasks/done/58-flaky-backend-client-abort-test/spec.md) | [#262](https://github.com/LuongCongThanh/store/pull/262) | 2026-12-23 |
| 62  | [JSON-LD tìm kiếm trỏ tới `/search`](../plan/tasks/done/62-json-ld-search-target/spec.md)      | [#263](https://github.com/LuongCongThanh/store/pull/263) | 2026-12-23 |
| 63  | [Test git bỏ biến `GIT_*` của hook](../plan/tasks/done/63-git-tests-ignore-hook-env/spec.md)   | [#261](https://github.com/LuongCongThanh/store/pull/261) | 2026-12-23 |

PR đóng ticket (#264) đặt `status: done`, chuyển thư mục sang `tasks/done/`, điền ngày merge trong report và chuyển dòng trong chỉ mục. `state.json` của delivery giữ đường dẫn cũ, vì PR `docs` chỉ được đổi file docs.

Ghi chú từ ba ticket:

- 58: nguyên nhân treo là GC thu gom signal do `new Request(..., { signal })` tạo, không phải thứ tự huỷ như spec giả định.
- 62: origin của JSON-LD lấy từ `NEXT_PUBLIC_SITE_URL` qua `readSiteOrigin()`; production phải đặt biến này đúng origin thật.
- 63: test git dùng `gitTestEnv()` để bỏ biến `GIT_*` mà hook truyền xuống.

## 3. Ticket sẵn sàng

| #   | Ticket                                                                             | Module / vùng code                                                                      | Ghi chú                                                           |
| --- | ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| 61  | [Thông báo mutation theo i18n](../plan/tasks/done/61-mutation-toast-i18n/spec.md)  | Hook `_lib/queries/` của `account`, `orders`, `checkout`; `src/lang/vi`, `src/lang/en`  | Phần còn lại của Phase 0; 58, 62, 63 đã merge như chỉ mục yêu cầu |
| 83  | [Tên danh mục theo ngôn ngữ](../plan/tasks/done/83-category-english-names/spec.md) | `products/_lib/api/catalog.mapper.ts`, breadcrumb và trạng thái không tìm thấy danh mục | Sau Phase 0; nghiệm thu SSR cần be-demo chạy                      |

## 4. Ticket chưa làm được

Contract Version tối thiểu là phiên bản đầu tiên chứa commit đóng các task be-demo tương ứng; bản mới nhất là `openapi-v0.22.2`.

| #      | Ticket                                                                                        | Module                  | Đang chờ                                                    |
| ------ | --------------------------------------------------------------------------------------------- | ----------------------- | ----------------------------------------------------------- |
| 50     | [Auth và session](../plan/tasks/todo/50-auth-session-real-api/spec.md)                        | `(auth)`                | Người duyệt; pin từ `openapi-v0.14.0`                       |
| 81, 82 | Đăng ký bằng Link kích hoạt, Đổi mật khẩu                                                     | `(auth)`, `account`     | 50; pin từ `openapi-v0.12.0` (81) và `openapi-v0.14.0` (82) |
| 51     | [Giỏ hàng server](../plan/tasks/todo/51-server-cart/spec.md)                                  | `cart`                  | 50; pin từ `openapi-v0.10.0`                                |
| 52     | [Đặt đơn COD](../plan/tasks/todo/52-cod-checkout-real-api/spec.md)                            | `checkout`              | 51                                                          |
| 53     | [Lịch sử đơn](../plan/tasks/todo/53-order-history-cancel/spec.md)                             | `orders`                | 52; pin từ `openapi-v0.19.0`                                |
| 84     | [Nghiệm thu lại catalog SSR](../plan/tasks/todo/84-catalog-real-api-reacceptance/spec.md)     | `products`              | Kho ảnh be-demo (presign 503)                               |
| 70     | [Form tư vấn may đo](../plan/tasks/todo/70-tailoring-consultation-form/spec.md)               | `home`                  | Endpoint be-demo                                            |
| 71, 75 | Người mẫu 3D trang chủ, Trình thiết kế 3D đợt 1                                               | `home`, `products` (3D) | Model vest                                                  |
| 78     | [Ngân sách KTX2](../plan/tasks/todo/78-ktx2-size-budget/spec.md)                              | Asset 3D                | KTX-Software                                                |
| 06     | [Vòng đời trả hàng](../plan/tasks/todo/06-order-return-lifecycle/spec.md)                     | `orders`                | Phase 4; spec viết lại trước khi Phase bắt đầu              |
| 57     | [Nâng dependency major](../plan/tasks/todo/57-major-dependency-upgrades/spec.md)              | Toàn repo               | Không xếp phase                                             |
| 77     | [Scene vải đầu trang danh sách](../plan/tasks/todo/77-listing-scroll-scene/spec.md)           | `products` (3D)         | Không blocker; làm độc lập trong nhánh 3D atelier           |
| 85     | [E2E tìm kiếm khi biên dịch nguội](../plan/tasks/todo/85-search-e2e-cold-start-flake/spec.md) | `e2e/`                  | Người duyệt                                                 |

## 5. Việc tiếp theo

1. Merge #264 sau khi người dùng xem.
2. Làm 61 (Phase 0), rồi 83.
3. Người duyệt quyết định thứ tự nâng Contract Version: từ `openapi-v0.9.0` lên bản mới có thể gồm Breaking Change (số minor tăng), nên nâng một lần trong ticket Phase 2 đầu tiên (50) và kiểm các consumer hiện có.
4. Người duyệt xem 85 và chuyển sang `ready-for-agent` khi muốn.
5. Comment đầu file `src/shared/config/env.ts` chỉ nhắc `readServerApiOrigin`; thêm `readSiteOrigin` ở PR code kế tiếp đụng file đó (PR `docs` không được đổi code).
