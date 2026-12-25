# Report 86

- **PR:** #280
- **Ngày merge:** 2026-12-25

## Đã làm

- Pin trong `scripts/gen-api.mjs` từ `openapi-v0.9.0` sang `openapi-v0.24.0`, bản mới nhất ngày 2026-12-24. Người dùng chọn bản này thay cho `openapi-v0.22.2`. `src/shared/api/generated/openapi.ts` sinh lại bằng `pnpm gen:api`.
- `ProductImage.colorId` thành `string | null`: `null` là ảnh chung của Sản phẩm (BR-CAT-05), mapper giữ nguyên giá trị.
- `useVariantSelection`: đã chọn màu thì gallery gồm ảnh của màu đó và ảnh chung, ảnh chính đứng đầu; chưa chọn màu, hoặc màu không có ảnh riêng và Sản phẩm không có ảnh chung, thì hiện mọi ảnh.
- `e2e/support/catalog-fixtures.ts`: thêm `readyToWear`, `bespoke`, `garmentType`, `fit` và `suitComponents` cho Sản phẩm Hàng có sẵn. `running-shoe-alpha` có thêm ảnh đen, ảnh trắng và một ảnh chung.

## Lệch so với spec và rủi ro còn lại

- Pin `openapi-v0.24.0` thay cho `openapi-v0.22.2`, đúng điều spec cho phép. So với `v0.22.2`, với 6 operation trong `ENDPOINTS.contract`, `v0.23.0` và `v0.24.0` chỉ thêm giá trị enum `code` của response lỗi. Hai bản này còn thêm path mới: `/api/v1/provinces*` và `/api/v1/admin/orders/{id}/hand-over`.
- `src/shared/api/backend-client.test.ts` nằm ngoài danh sách `allow-test-changes`, nhưng phải sửa để `tsc` xanh: login nay bắt buộc header `X-Client-Surface`, còn `/api/v1/cart/items` đã bị bỏ. Hai test chỉ đổi request (thêm header; dùng `/api/v1/cart/me/items` với body giống hệt), không đổi assertion nào.
- AC05 chạy với be-demo local đang phục vụ đúng tập path của `openapi-v0.22.2`, không phải `v0.24.0` (người dùng chọn). Ảnh trong dữ liệu local đều là ảnh chung nhưng có `url: null`, nên trang chi tiết chỉ hiện placeholder. Cách gallery hiện ảnh chung được kiểm bằng test hook và E2E.
- Sản phẩm chỉ May đo vẫn hiện giá 0 (lỗi có từ trước, ngoài phạm vi theo spec).

## Test cũ đã chạm

- `useVariantSelection.test.ts`: test "falls back to all images" mô tả hành vi cũ (màu đã chọn chỉ hiện ảnh của màu đó). Nó được thay bằng bốn case TC-IMG-002..005 theo bảng quyết định chọn màu × ảnh riêng × ảnh chung.
- `backend-client.test.ts`: hai test đổi request như trên, giữ assertion.

## Kiểm tra

- Gate `verify` với `CI=true`: lint, typecheck, test, E2E (`catalog`, `pdp`, `search`, `home` 20/20, không retry), boundaries, `docs:check`, `build:ci`, `lint:tooling`, `test:tooling` đều xanh. Summary: `.delivery/86-api-contract-bump/logs/gate/verify/summary.md`.
- `pnpm gen:api` chạy lại cho file giống hệt.
- TC-IMG-002, TC-IMG-004 và TC-IMG-006 đỏ trước khi sửa hook. TC-IMG-003 và TC-IMG-005 xanh từ trước vì chúng chốt các nhánh giữ nguyên hành vi.
- E2E local với 4 worker đỏ ngẫu nhiên, kể cả trên `dev` HEAD (3/3 lần, mỗi lần một test khác). Với 1 worker thì xanh. Chi tiết: `.delivery/86-api-contract-bump/logs/e2e-parallel-flake.md`. Job E2E của CI (`production-browser`) đang tắt theo ticket 87, nên CI không chạy E2E cho PR này.

Bằng chứng: `evidence/86-api-contract-bump/INDEX.md`.

## Acceptance criteria: chạy tay

- AC05: build production trỏ vào be-demo `http://localhost:8080`. HTML server của `/vi/products`, `/en/products`, `/vi/products/leather-belt` và `/en/products/leather-belt` đều trả 200 và chứa tên Sản phẩm. `pnpm test:e2e:real-backend` 3/3. Chi tiết: `evidence/86-api-contract-bump/ssr-be-demo.md`.

## Đề xuất cho môi trường
