---
status: ready-for-agent
blocked-by: []
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: true
---

# Spec 86: Nâng API Contract lên `openapi-v0.22.2`

Branch: `chore/86-api-contract-bump`

Cross-repo blocked by: —

## Problem Statement

Storefront pin `openapi-v0.9.0` trong `scripts/gen-api.mjs`, còn be-demo đã phát hành tới `openapi-v0.22.2`. Ticket Phase 2 cần endpoint chỉ có ở bản mới hơn (50 từ `openapi-v0.14.0`, 53 từ `openapi-v0.19.0`, 81 từ `openapi-v0.12.0`, 82 từ `openapi-v0.14.0`). Workflow `contract-bump.yml` lẽ ra mở PR nâng pin, nhưng mọi lần chạy đều bỏ qua vì secret `CONTRACT_BUMP_TOKEN` chưa được đặt.

So sánh `openapi.json` của hai tag (ngày 2026-12-23), các operation Storefront đang gọi (`ENDPOINTS.contract` trong `src/shared/api/endpoints.ts`) thay đổi như sau:

- `GET /api/v1/products` và `GET /api/v1/products/slug/{slug}`: thêm trường bắt buộc `readyToWear`, `bespoke`, `garmentType`, `fit` (chi tiết thêm `suitComponents`) theo ADR 0019 của be-demo; `weightGrams` nullable; `images[].colorId` của chi tiết nullable. `colorId` null là ảnh chung của Sản phẩm, hiện với mọi màu và với May đo (BR-CAT-05).
- Response lỗi thêm trường `code` (enum); `POST /api/v1/auth/refresh` thêm response 503.
- 13 path bị bỏ (role admin, `/api/v1/auth/me`, `/api/v1/auth/resend-verification`, `/api/v1/auth/reset-password`, `/api/v1/auth/verify-email`, `/api/v1/cart*` của giỏ vãng lai); không path nào nằm trong `ENDPOINTS.contract`.

Hệ quả khi sinh lại type:

- `ProductImage.colorId: string` trong `products/_lib/api/catalog.api.ts` không còn khớp DTO, nên `tsc` lỗi.
- `e2e/support/catalog-fixtures.ts` khai báo fixture bằng type DTO và thiếu các trường bắt buộc mới.
- `useVariantSelection` chỉ hiện ảnh của màu đang chọn và chỉ rơi về toàn bộ ảnh khi màu đó không có ảnh riêng. Ảnh chung vì vậy không hiện cùng ảnh của một màu, trái với BR-CAT-05.

## Solution

- Đổi pin trong `scripts/gen-api.mjs` sang `openapi-v0.22.2`, rồi chạy `pnpm gen:api`. Nếu lúc bắt đầu ticket đã có bản mới hơn, pin bản mới nhất và so lại các operation trong `ENDPOINTS.contract`. Không sửa `src/shared/api/generated/openapi.ts` bằng tay.
- `ProductImage.colorId` thành `string | null`; mapper giữ nguyên `null`.
- Gallery trang chi tiết: khi đã chọn màu, hiện ảnh của màu đó cùng ảnh chung; chưa chọn màu thì hiện mọi ảnh; ảnh chính đứng đầu. Nếu màu đã chọn không có ảnh riêng và Sản phẩm không có ảnh chung, giữ cách hiện toàn bộ ảnh như hiện tại.
- Cập nhật fixture E2E và test mapper theo các trường bắt buộc mới.

Ngoài phạm vi:

- Ánh xạ `readyToWear`, `bespoke`, `garmentType`, `fit`, `suitComponents` vào model và mọi UI May đo, Giá từ hay bộ lọc theo loại trang phục.
- Sản phẩm không bán Hàng có sẵn (không có Biến thể): `useVariantSelection` hiện giá 0. Lỗi này đã có với API thật trước khi nâng pin; cách hiện giá cho Sản phẩm chỉ May đo cần quyết định và ticket riêng.
- Endpoint auth, giỏ, checkout và đơn hàng (ticket 50–53).
- Đặt secret `CONTRACT_BUMP_TOKEN` cho workflow (việc của người quản trị repo).

`allow-test-changes: true` chỉ cho fixture trong `e2e/support/`, test mapper và test của gallery; không nới assertion của test khác.

## Acceptance criteria

- [ ] `scripts/gen-api.mjs` pin `openapi-v0.22.2` (hoặc bản mới nhất lúc bắt đầu, ghi trong report); chạy lại `pnpm gen:api` không tạo diff; bước kiểm diff contract của CI xanh.
- [ ] Mọi path trong `ENDPOINTS.contract` vẫn có trong contract (kiểm bằng `satisfies` khi `pnpm typecheck`).
- [ ] Mapper giữ ảnh có `colorId: null` thành ảnh chung, có unit test.
- [ ] Trang chi tiết: chọn một màu thì hiện ảnh của màu đó cùng ảnh chung, ảnh chính đứng đầu; có test ở seam hook hoặc component.
- [ ] Danh sách catalog và trang chi tiết render SSR với be-demo local ở Contract Version mới, cả `vi` và `en`; bằng chứng ghi trong report.
- [ ] `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm build` xanh; các spec catalog của `pnpm test:e2e` xanh với fixture đã cập nhật.

## Comments

- 2026-12-23: Người dùng chuyển sang `ready-for-agent`: không phụ thuộc ticket khác. Thứ tự giao: 86 → 85 → 57, vì 85 cũng sửa `e2e/support/` và `vitest` 5 của 57 có thể đổi kết quả test.
