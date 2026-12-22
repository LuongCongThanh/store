# Report 49

- **PR** [#252](https://github.com/LuongCongThanh/store/pull/252)
- **Ngày merge** 2026-12-20

## Đã làm

Bản production từ dev ff389dc, chưa gồm ticket 60. Ngày 19/12/2026 danh sách và slug trả 500. Ngày 20/12 chạy lại trên cùng backend localhost cổng 8080, cả ba smoke test qua. **Chưa đạt nghiệm thu đầy đủ.** Có lỗi tên tiếng Anh và thiếu dữ liệu để kiểm tra một số quy tắc.

Qua Admin API tạo cây thu-nghiem-49 / nhanh-49 / ao-thu-49, sản phẩm ao-thu-sf49 và SKU SF49-M-BLK. Đã lưu trữ sản phẩm, ẩn danh mục gốc và xác nhận nhánh biến mất khỏi API công khai. Không sửa bản ghi có trước.

## Lệch so với spec và rủi ro còn lại

Frontend pin openapi-v0.9.0. Swagger /docs-json công bố info.version 1.0, chưa xác minh tag runtime. Không tìm thấy checklist workspace trong checkout. Backend đòi ba ảnh khi kích hoạt (400), presign trả 503 Image storage is not configured. Chưa thể tạo sản phẩm active riêng. Khi API categories trả 429, không dùng phản hồi đó làm bằng chứng cache.

## Test cũ đã chạm

Không sửa test. Node 24.22.2, pnpm 11.24.0, Next 16.4.6, Playwright 1.65.1 và Chromium 159.0.8154.6.

## Kiểm tra

```bash
pnpm exec vitest run prefetchCatalog.test prefetchHome.test catalog.mapper.test useVariantSelection.test scripts/check-docs.test.ts
API_ORIGIN=http://localhost:8080 NEXT_PUBLIC_SITE_URL=http://localhost:3102 NEXT_PUBLIC_API_MOCKING=false pnpm build
pnpm check:no-msw
E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend
curl -i 'http://localhost:8080/api/v1/products?limit=1'
curl -i 'http://localhost:8080/api/v1/products/slug/no-such-slug-ticket49'
```

59/59 test cục bộ qua. Build và kiểm tra loại MSW qua. Lần đầu Playwright thật thất bại 2/3. Proxy trả 500 thay vì 200, test SSR dừng khi kiểm tra cấu trúc phản hồi. Chỉ ca refresh thiếu cookie trả 401 đúng dự kiến.

Ngày 20/12/2026 lúc 09h22 GMT+7 chạy lại cùng cấu hình, thêm --reporter=list. Proxy 200, tên sản phẩm đầu có trong HTML /vi/products, refresh thiếu cookie trả 401. Cả ba ca qua.

## Acceptance criteria: chạy tay

Chạy next start trên cổng 3102. So sánh API public, HTML và Chromium với mock tắt.

| AC  | Quan sát ngày 20/12                                                                                                                                                                                                                                                                           | Kết luận                                               |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| 01  | Cả 10 sản phẩm public đều ACTIVE. Slug thử trả 404 ở DRAFT và ARCHIVED. Trang chi tiết báo không tìm thấy, tìm SF49 trả 0. Chưa có sản phẩm active trong nhánh ẩn để kiểm tra.                                                                                                                | Một phần                                               |
| 02  | /vi/home khớp thứ tự API newest limit=5 gồm Canvas Tote Bag, Leather Belt, Leather Loafers, Running Sneakers và Chino Trousers. Hero và editorial do storefront quản lý.                                                                                                                      | Đạt                                                    |
| 03  | /vi/categories/shirts và /vi/search?q=shirt hiện bốn sản phẩm. size=M&color=BLK trả Classic Cotton T-Shirt. sortBy=price_asc tăng từ 150.000 đến 1.200.000 đồng. page=2 rỗng với 10 bản ghi và limit=12. ao và áo cùng rỗng, chưa chứng minh bỏ dấu, phân trang có dữ liệu và lọc qua ba cấp. | Một phần                                               |
| 04  | /vi/products/classic-cotton-t-shirt có breadcrumb, ba sản phẩm liên quan, biến thể M đen và L trắng giá 199.000 đồng đúng effectivePrice. Cả ba ảnh thiếu URL và colorId. Không có khuyến mãi đang chạy.                                                                                      | Một phần                                               |
| 05  | /en/categories/ao-thu-49 hiện Áo thử 49 dù nameEn là Trial Shirts 49. /en/categories/nhanh-49 hiện Nhánh 49 khi thiếu bản dịch.                                                                                                                                                               | Lỗi [83](../../todo/83-category-english-names/spec.md) |
| 06  | Sau PATCH isVisible qua Admin API, GET categories 200 đầu tiên thấy nhánh sau 4 ms khi bật và không còn nhánh sau 5 ms khi tắt. Đây là thời gian tới lần đọc API đầu tiên, không phải độ trễ AC yêu cầu. Chưa đo độ trễ hiển thị trên từng route, thay đổi giá và lưu trữ sản phẩm đang bán.  | Một phần                                               |
| 07  | Chọn Đen rồi M, Trắng rồi L. Chromium xác nhận aria-pressed và nút add-to-cart disabled ở cả hai tổ hợp hợp lệ.                                                                                                                                                                               | Đạt                                                    |
| 08  | Đã ghi cả hai lần chạy, môi trường, pin và giới hạn.                                                                                                                                                                                                                                          | Đạt                                                    |

### Yêu cầu xử lý cho be-demo

Cần môi trường local hỗ trợ ảnh và bộ dữ liệu riêng đủ hơn 12 sản phẩm, tên có dấu, ảnh theo màu và giá khuyến mãi. Kiểm tra lại AC01, 03, 04, 06 sau khi có dữ liệu. Lỗi 500 ban đầu không còn tái hiện và chưa rõ nguyên nhân, nên có thể là lỗi lúc có lúc không. requestId danh sách `19c919bd-b7a7-40b6-ad55-3867688183b4`. Chưa mở ticket ở be-demo cho các yêu cầu này.
