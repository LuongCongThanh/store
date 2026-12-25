# 86-api-contract-bump: Nâng API Contract lên openapi-v0.24.0 — Spec

|                 |                                                                                                              |
| --------------- | ------------------------------------------------------------------------------------------------------------ |
| Ticket          | [86-api-contract-bump](../../../docs/supporting/plan/tasks/todo/86-api-contract-bump/spec.md) · e16fafe969be |
| Linked docs     | be-demo release `openapi-v0.24.0` (`openapi.json`, 2026-12-24); BR-CAT-05 trong `GLOSSARY.md` của be-demo    |
| API contract    | `scripts/gen-api.mjs` (pin) → `src/shared/api/generated/openapi.ts`                                          |
| External status | be-demo đã phát hành `openapi-v0.22.2`, `v0.23.0`, `v0.24.0` (Latest)                                        |

## 1. What the ticket does

Storefront pin `openapi-v0.9.0`. Ticket nâng pin lên bản mới nhất (`openapi-v0.24.0`, Q1), sinh lại type, sửa chỗ type mới làm vỡ (`ProductImage.colorId` nullable, fixture E2E thiếu trường bắt buộc, test transport dùng path đã bỏ), và cho gallery trang chi tiết hiện ảnh chung (`colorId: null`) cùng ảnh của màu đang chọn (BR-CAT-05). Không ánh xạ trường May đo.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                                                          | Owner   | Other service does | This project does               | Screen / area  | Mockup |
| ---- | --------------------------------------------------------------------------------------------------------------------------------- | ------- | ------------------ | ------------------------------- | -------------- | ------ |
| AC01 | `gen-api.mjs` pin `openapi-v0.22.2` (hoặc bản mới nhất, ghi trong report); `pnpm gen:api` không tạo diff; CI contract xanh        | local   | Phát hành contract | Pin `v0.24.0`, sinh lại type    | `gen-api.mjs`  | —      |
| AC02 | Mọi path trong `ENDPOINTS.contract` vẫn có trong contract (`satisfies` khi `pnpm typecheck`)                                      | local   | —                  | `typecheck` xanh                | `endpoints.ts` | —      |
| AC03 | Mapper giữ ảnh có `colorId: null` thành ảnh chung, có unit test                                                                   | local   | `colorId` nullable | `colorId` nullable; test mapper | mapper         | —      |
| AC04 | Chọn một màu thì hiện ảnh của màu đó cùng ảnh chung, ảnh chính đứng đầu; test ở seam hook hoặc component                          | local   | —                  | Gộp ảnh màu + ảnh chung         | PDP gallery    | —      |
| AC05 | Danh sách catalog và trang chi tiết render SSR với be-demo local ở Contract Version mới, cả `vi` và `en`; bằng chứng trong report | display | Chạy API           | Đọc HTML server 4 trang         | PLP, PDP       | —      |
| AC06 | `pnpm lint`, `typecheck`, `test`, `format:check`, `build` xanh; spec catalog của `pnpm test:e2e` xanh với fixture mới             | local   | —                  | Fixture E2E; gate               | Toàn app       | —      |

To code: AC01–AC04, AC06. Display (kiểm với be-demo local): AC05.

## 3. API

| API                                                | Change  | Request / response change                                                                                                         | AC               |
| -------------------------------------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| `GET /products`, `/products/slug/{slug}`           | changed | Bắt buộc mới `readyToWear`, `bespoke`, `garmentType`, `fit` (+`suitComponents` ở chi tiết), chưa đọc; `images[].colorId` nullable | AC03, AC04, AC06 |
| Lỗi của `ENDPOINTS.contract`; `POST /auth/refresh` | changed | Thêm `code` (enum), refresh thêm 503                                                                                              | AC02             |
| `POST /auth/login` (chỉ test)                      | changed | Header bắt buộc `X-Client-Surface`                                                                                                | AC02             |
| 13 path (giỏ vãng lai, `/auth/me`, …)              | removed | Không có trong `ENDPOINTS.contract`; test dùng `/cart/items` → `/cart/me/items`                                                   | AC02             |
| `/provinces*`, `/admin/orders/{id}/hand-over`      | new     | Chưa dùng                                                                                                                         | —                |

New errors to handle: không.

## 4. Screens / modules

- `gen-api.mjs`, `generated/openapi.ts`; `catalog.api.ts`, `catalog.mapper.ts`; `useVariantSelection.ts` (bảng Q3).
- `e2e/support/catalog-fixtures.ts`, `e2e/pdp.spec.ts`; `backend-client.test.ts` (Q2).

## 5. Questions and decisions

| #   | AC   | What is unclear                                                               | Options                         | Recommendation (bound to the AC)               | Decision                                           | Source                                     | Long-lived? |
| --- | ---- | ----------------------------------------------------------------------------- | ------------------------------- | ---------------------------------------------- | -------------------------------------------------- | ------------------------------------------ | ----------- |
| Q1  | AC01 | Pin bản nào: user nói v0.22.2, spec nói bản mới nhất                          | v0.22.2 / v0.24.0               | v0.24.0: chỉ thêm enum lỗi, path mới           | openapi-v0.24.0                                    | user, 2026-12-24                           | no          |
| Q2  | AC02 | backend-client.test.ts lỗi tsc: login cần X-Client-Surface, /cart/items bị bỏ | sửa request / bỏ test           | Chỉ đổi request; giữ assertion                 | Như khuyến nghị                                    | default: AC06; không nới assertion         | no          |
| Q3  | AC04 | Màu không có ảnh riêng nhưng có ảnh chung                                     | Ảnh chung / mọi ảnh             | Ảnh chung                                      | Ảnh chung; rỗng → mọi ảnh                          | ticket Solution, gallery                   | no          |
| Q4  | AC06 | Giá trị trường mới trong fixture E2E                                          | Hàng có sẵn / May đo            | Hàng có sẵn, bespoke tắt                       | Như khuyến nghị                                    | default: ngoài phạm vi ánh xạ May đo       | no          |
| Q5  | —    | Delivery target                                                               | review / commit / push / pr     | pr                                             | pr                                                 | AGENTS.md: task ready-for-agent được mở PR | no          |
| Q6  | AC05 | be-demo local có thay đổi chưa commit trên branch khác                        | Chạy repo đó / worktree tại tag | Worktree tại tag                               | be-demo :8080 (path = v0.22.2); report ghi so sánh | user, 2026-12-24                           | no          |
| Q7  | AC06 | E2E flaky khi chạy 4 worker, có cả trên dev HEAD                              | chấp nhận / dừng                | Chấp nhận; bằng chứng với `CI=true` (1 worker) | Như khuyến nghị                                    | user, 2026-12-24                           | no          |

New glossary terms: none.

## 7. Source change history

Chưa thay đổi.
