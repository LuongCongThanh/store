# AC05: SSR với be-demo local (2026-12-24)

Backend: be-demo đang chạy ở `http://localhost:8080` (process `dist/main` trong checkout be-demo của người dùng). Tập path của `/docs-json` khớp đúng `openapi-v0.22.2`: thiếu 2 path của `v0.23.0` (`/api/v1/provinces`, `/api/v1/provinces/{code}/wards`) và 1 path của `v0.24.0` (`/api/v1/admin/orders/{id}/hand-over`). Với 6 operation trong `ENDPOINTS.contract`, `v0.22.2` → `v0.24.0` chỉ thêm giá trị enum `code` của response lỗi (spec Q6).

Build và chạy:

```bash
API_ORIGIN=http://localhost:8080 NEXT_PUBLIC_SITE_URL=http://localhost:3102 NEXT_PUBLIC_API_MOCKING=false pnpm build
API_ORIGIN=http://localhost:8080 NEXT_PUBLIC_SITE_URL=http://localhost:3102 NEXT_PUBLIC_API_MOCKING=false pnpm start --port 3102
```

Đọc HTML server (fetch, không chạy JavaScript) của listing và chi tiết ở hai locale:

```text
backend http://localhost:8080: total 10 products; first "Canvas Tote Bag"; images in first page: 0 by color, 30 shared (colorId null)
PASS GET /vi/products -> 200, server HTML contains "Canvas Tote Bag": true, lang=vi
PASS GET /en/products -> 200, server HTML contains "Canvas Tote Bag": true, lang=en
PASS GET /vi/products/leather-belt -> 200, server HTML contains "Leather Belt": true, lang=vi
PASS GET /en/products/leather-belt -> 200, server HTML contains "Leather Belt": true, lang=en
```

Smoke có sẵn trên cùng bản build: `E2E_BACKEND_ORIGIN=http://localhost:8080 pnpm test:e2e:real-backend` → 3 passed.

Giới hạn: mọi ảnh của dữ liệu local là ảnh chung (`colorId: null`) nhưng có `url: null` (storage chưa cấu hình), nên mapper bỏ chúng và gallery hiện placeholder. Bằng chứng này cho thấy response có `colorId: null` được nhận và render SSR không lỗi; cách gallery hiện ảnh chung được kiểm bằng TC-IMG-002..006.
