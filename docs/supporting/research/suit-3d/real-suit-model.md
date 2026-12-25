# Các cách có model 3D giống Bộ vest thật

> **Tài liệu bổ trợ**: chỉ tham khảo, không phải luật.

- Ngày khảo sát: 2026-12-25, chưa thử cách nào
- Trạng thái: Đang mở
- Quyết định ở: [Model Người mẫu 3D](../../../canonical/business/product-3d-viewer.md#model-người-mẫu-3d) đã chốt ưu tiên thuê người dựng

Theo bản đang làm ngày khảo sát (chưa merge), khung 3D dùng một mô hình vest minh họa dựng bằng code. File này so các cách để thay nó bằng model đúng mẫu.

## So sánh

Cột phù hợp là nhận định khi khảo sát, đối chiếu với yêu cầu tách mesh, UV và license trong [brief asset](../3d/vest-asset-brief.md).

| Cách                                       | Chi phí công cụ                                     | Phù hợp với brief                                           | Rủi ro chính                                                     |
| ------------------------------------------ | --------------------------------------------------- | ----------------------------------------------------------- | ---------------------------------------------------------------- |
| **Thuê người dựng**                        | Chưa có báo giá                                     | Cao, vì brief viết cho cách này                             | Tiền, quyền sử dụng, thời gian duyệt mẫu                         |
| **Tự dựng từ rập bằng Marvelous Designer** | Khoảng 39 USD mỗi tháng cho gói cá nhân             | Khá: vải rủ theo rập may, còn phải tách mesh, UV và làm nhẹ | Phải học phần mềm và có rập may của mẫu                          |
| **Tự dựng bằng Blender**                   | 0 đồng                                              | Khá nếu tay nghề tốt                                        | Mất nhiều thời gian nhất để ve, vai và nếp vải trông thật        |
| **Quét từ ảnh (photogrammetry)**           | RealityScan miễn phí khi doanh thu dưới 1 triệu USD | Thấp: ra một khối liền, vải dính sẵn màu nên khó đổi vải    | Vải đen trơn dễ quét hỏng                                        |
| **Sửa mô hình hiện tại trong code**        | 0 đồng                                              | Chỉ để minh họa                                             | Khó đạt mức giống thật, dễ tốn công mà vẫn không thay được model |

Nguồn giá, đều cần kiểm lại trước khi mua:

- Marvelous Designer: [một trang tổng hợp giá](https://www.thegeeksclub.com/platforms/marvelous-designer/pricing/), chưa đối chiếu với trang giá của hãng. Hãng có [hướng dẫn về dùng thương mại](https://www.marvelousdesigner.com/explore/guide/3d-clothing-software-commercial-licensing-monetization).
- RealityScan: [trang license](https://www.realityscan.com/license?lang=en-us).

## Vì sao không quét Bộ vest đen

Phần mềm quét ghép ảnh bằng các điểm đặc trưng trên bề mặt. Vải đen trơn gần như không có điểm nào để bám. Trên [diễn đàn RealityCapture](https://forums.unrealengine.com/t/how-to-solve-the-scan-wearing-black-clothes-does-not-work/708594), tên cũ của RealityScan, một người chụp khoảng 100 tấm người mặc đồ đen và phần váy đen không dựng được. Các câu trả lời gợi ý tăng sáng vùng tối, chiếu hoa văn lên vải hoặc dùng máy quét chiều sâu. Đây là một trường hợp từ năm 2017, chưa thử với bản hiện nay.

Ngay cả khi quét thành công, kết quả là một khối liền. Người mua sẽ không đổi được riêng vải, ve hay cúc như [đợt 1–3](../../../canonical/business/product-3d-viewer.md#hiển-thị) yêu cầu.

36 tấm Ảnh 360° cũng không thay cho bộ ảnh quét. Chúng chỉ có một độ cao, còn quét cần nhiều độ cao và ảnh chồng nhau.

## Khuyến nghị

1. Giữ quyết định thuê người dựng. Dùng buổi chụp Ảnh 360° để có ảnh và số đo gửi kèm brief.
2. Xin báo giá riêng cho kiểu cổ điển trước, như brief đã chia.
3. Chỉ tự học Marvelous Designer hoặc Blender nếu báo giá vượt ngân sách và chấp nhận chờ lâu hơn.
4. Đừng đầu tư thêm nhiều vào mô hình dựng bằng code để làm cho nó giống thật.

## Câu hỏi còn mở và chưa xác minh

- Ngân sách và người dựng chưa có. Đây là điểm chặn lớn nhất.
- Gói cá nhân của Marvelous Designer có áp dụng cho cửa hàng này không, và có xuất được GLB không.
- Chưa khảo sát công cụ AI tạo model từ ảnh. Trước khi thử, cần xem license, khả năng tách mesh và độ đúng của mặt lưng.
- Chưa tìm được nguồn đáng tin về Gaussian splatting cho quần áo tối màu.
