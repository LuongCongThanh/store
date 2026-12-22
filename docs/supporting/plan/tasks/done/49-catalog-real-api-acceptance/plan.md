# Plan 49 — Nghiệm thu catalog SSR

Branch `docs/49-catalog-real-api-acceptance` từ dev. Một PR tài liệu.

## Phạm vi

Ghi bằng chứng tại report.md và metric.md cạnh spec. Giữ nguyên source, test và dữ liệu hiện hữu.

## Seams kiểm thử

S1 đối chiếu API public với HTML production và trình duyệt, chỉ dùng Admin API cho dữ liệu test riêng. Theo G1 chỉ dùng backend cổng 8080, không tạo hoặc migrate DB.

## Các bước

1. [x] AC1–2 kiểm tra trạng thái công bố, nhánh ẩn và năm sản phẩm mới nhất trên Home.
2. [x] AC3–5 kiểm tra cây ba cấp, lọc, tìm kiếm, sắp xếp, URL, PDP, giá và bản dịch vi/en.
3. [x] AC6–7 đo thời gian sau thay đổi giá, ẩn danh mục, lưu trữ và kiểm tra nút giỏ hàng.
4. [x] AC8 ghi lệnh pnpm build, Playwright production, phiên bản, kết quả và giới hạn, chạy pnpm docs:check và pnpm format:check.

## Rủi ro

Backend cổng 8080 trả HTTP 500 khi đọc sản phẩm. Ghi rõ ca bị chặn và lỗi theo repo sở hữu. Không thay dữ liệu thật bằng fixture để kết luận.
