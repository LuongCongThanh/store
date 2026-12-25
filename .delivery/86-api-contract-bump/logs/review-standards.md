# Review Standards — ticket 86 (worker riêng, base `b15244f`, `review-standards.diff`)

Kết luận: không có blocker; 1 should-fix, 2 nit.

Đạt: `ProductImage.colorId: string | null` có JSDoc đúng contract; mapper không cần đổi; fixture E2E lấy type từ contract sinh ra, dùng `satisfies Pick<…>`; `backend-client.test.ts` chỉ đổi request, giữ assertion; test hook nhỏ, một hành vi mỗi test; không `any`, non-null assertion hay barrel mới.

- S1 (should-fix) `catalog.mapper.test.ts:73`: TC-IMG-001 thêm `as unknown as Schemas['StorefrontProductDetailResponseDto']`. Chuẩn: `typescript-strict-style.md:22` "Never use `as any`, `as unknown as T`…". Cùng file có 6 chỗ cũ (dòng 13, 27, 33, 36, 54, 110). Đề xuất: builder DTO hợp lệ (`testing.md:41`).
- S2 (nit) `e2e/support/catalog-fixtures.ts:164`: `productImage` 4 tham số theo vị trí, có boolean. `solid-patterns.md:28-29` chỉ áp `src/**`. Report only.
- S3 (nit): tên test dùng `[TC-IMG-00x]` thay vì mã kịch bản `SF-CAT-04` (`strategy.md:35`); repo đã có ≥10 file dùng `[TC-…]`. Report only.
