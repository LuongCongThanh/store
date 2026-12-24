# Gotchas: be-demo

- **API sản phẩm trả 500 dù health check trả 200** — cause: health không kiểm dữ liệu catalog và dịch vụ ảnh. Fix: gọi thử endpoint sản phẩm và kiểm dịch vụ ảnh trước khi tạo sản phẩm test. (49-catalog-real-api-acceptance)
