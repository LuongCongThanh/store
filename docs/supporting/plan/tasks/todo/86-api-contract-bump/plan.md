# Plan 86: Nâng API Contract lên `openapi-v0.24.0`

Branch: `chore/86-api-contract-bump` (từ `dev`). Một PR, không breaking change cho người dùng. Plan chi tiết: `.delivery/tickets/86-api-contract-bump/86-api-contract-bump-plan.md`.

Người dùng chốt pin `openapi-v0.24.0` (bản mới nhất lúc bắt đầu, 2026-12-24) thay vì `openapi-v0.22.2`. So với `v0.22.2`, `v0.23.0` và `v0.24.0` chỉ thêm giá trị enum `code` của response lỗi và thêm path (`/api/v1/provinces*`, `/api/v1/admin/orders/{id}/hand-over`), không đổi 6 operation trong `ENDPOINTS.contract`.

## Phạm vi

- `scripts/gen-api.mjs`: pin `openapi-v0.24.0`; `pnpm gen:api` sinh lại `src/shared/api/generated/openapi.ts`.
- `products/_lib/api/catalog.api.ts`: `ProductImage.colorId: string | null` (`null` = ảnh chung, BR-CAT-05); `catalog.mapper.ts` giữ nguyên giá trị.
- `products/_lib/hooks/useVariantSelection.ts`: khi đã chọn màu, gallery là ảnh của màu đó cùng ảnh chung; chưa chọn màu thì mọi ảnh; tập rỗng thì mọi ảnh; ảnh chính đứng đầu.
- `e2e/support/catalog-fixtures.ts`: thêm `readyToWear`, `bespoke`, `garmentType`, `fit` và `suitComponents` cho Sản phẩm Hàng có sẵn.
- `src/shared/api/backend-client.test.ts`: login gửi header bắt buộc `X-Client-Surface`; test retry POST dùng `/api/v1/cart/me/items` (path cũ `/api/v1/cart/items` đã bị bỏ, body giống hệt). Assertion giữ nguyên.
- Ngoài phạm vi: ánh xạ trường May đo, giá Sản phẩm chỉ May đo, endpoint auth/giỏ/checkout/đơn hàng, secret `CONTRACT_BUMP_TOKEN`.

## Seams kiểm thử

- Unit: `catalog.mapper.test.ts` (TC-IMG-001).
- Hook: `useVariantSelection.test.ts` (TC-IMG-002..005, bảng quyết định chọn màu × ảnh riêng × ảnh chung).
- Typecheck: `satisfies Record<string, ContractPath>` trong `endpoints.ts` (AC02).
- E2E: spec `catalog`, `pdp`, `search`, `home` với fixture mới.
- SSR: build production trỏ vào be-demo local đang chạy ở `:8080` (người dùng chọn; tập path của nó là `openapi-v0.22.2`), đọc HTML server của listing và chi tiết ở `vi` và `en`.

## Các bước

1. [x] S1: pin, sinh type, `ProductImage.colorId`, test mapper, fixture E2E, test transport.
2. [x] S2: gallery theo màu cùng ảnh chung, test hook.
3. [ ] Gate final, SSR với be-demo local, review, report.

## Rủi ro

- Sản phẩm chỉ May đo (không có Biến thể) vẫn hiện giá 0: lỗi có trước, ngoài phạm vi (ticket riêng).
- AC05 chạy trên be-demo phục vụ `openapi-v0.22.2`; với `ENDPOINTS.contract` hai bản chỉ khác enum `code` của lỗi.
- E2E local 4 worker đỏ ngẫu nhiên, cả trên `dev`; gate và bằng chứng chạy với `CI=true` (1 worker).
