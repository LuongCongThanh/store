# Report 83

- **PR:** [#278](https://github.com/LuongCongThanh/store/pull/278)
- **Ngày merge:** 2026-12-24

## Đã làm

- `CategoryNode` có `nameEn?: string`; mapper giữ tên Việt trong `name` và chỉ thêm `nameEn` khi API có bản dịch.
- `useCategoryTree` chọn tên theo locale bằng `select` (`localizeCategoryData` trong `catalogQuery.ts`): `en` dùng `nameEn`, thiếu thì dùng tên Việt. Cache không có locale nên đổi locale không gọi lại API; mọi nơi đọc cây (trang danh mục, `CategoryNav`, menu desktop và mobile) đổi tên theo.
- Trang danh mục lấy breadcrumb và thông báo không tìm thấy qua `product.categoryPage.*` ở `src/lang/{vi,en}/product.json`.
- Fixture E2E thêm `khan-quang` (có `nameEn`) và `that-lung` (thiếu) dưới `accessories`.

## Lệch so với spec và rủi ro còn lại

- Chưa có nút đổi ngôn ngữ, nên đổi locale trên cache kiểm ở test hook (spec Q6).
- HTML server chỉ có fallback Suspense: E2E kiểm HTML không chứa tên của locale kia và hydrate không lỗi (spec Q7).
- `MobileNav` còn "Tất cả {name}" viết cứng: ngoài phạm vi (spec Q3).

## Kiểm tra

- Unit và component: 4 file, 20 test; E2E `e2e/catalog.spec.ts` 7/7 với 1 worker. Mọi test mới đỏ trước khi sửa code.
- `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm docs:check`, `pnpm build:ci`: xanh (gate `.delivery/83-category-english-names/logs/gate/verify/summary.md`).
- Job CI production browser đang tạm tắt (ticket 87), nên CI không chạy E2E của PR này.

Bằng chứng: `evidence/83-category-english-names/INDEX.md`.
