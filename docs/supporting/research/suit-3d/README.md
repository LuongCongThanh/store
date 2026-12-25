# Xem Bộ vest từ mọi phía: 3D và Ảnh 360°

> **Tài liệu bổ trợ**: chỉ tham khảo, không phải luật.

- Ngày khảo sát: 2026-12-25
- Trạng thái: Tạm dừng phần code, chờ ảnh chụp Bộ vest thật
- Quyết định ở: [Trình thiết kế 3D](../../../canonical/business/product-3d-viewer.md), [ADR 0008](../../../canonical/adr/0008-3d-is-the-main-storefront-experience.md). Ảnh 360° chưa có Ticket.

Câu hỏi: làm sao để người mua xoay và xem một Bộ vest từ mọi phía trên trang chi tiết?

## Kết luận

Giữ khung 3D làm trải nghiệm chính và thêm Ảnh 360° của Bộ vest thật vào phần ảnh (chốt với người dùng 2026-12-25). Hai thứ trả lời hai câu hỏi khác nhau của người mua:

|                 | Khung 3D                                         | Ảnh 360°                                       |
| --------------- | ------------------------------------------------ | ---------------------------------------------- |
| Trả lời câu hỏi | "Đổi màu, ve, cúc thì trông thế nào?"            | "Bộ vest thật, vải và đường may trông ra sao?" |
| Nguồn hình      | Mô hình dựng bằng code, sau này là model thật    | Ảnh chụp Bộ vest thật                          |
| Đổi lựa chọn    | Có                                               | Không, mỗi màu phải chụp một bộ ảnh riêng      |
| Độ thật của vải | Minh họa, chưa đối chiếu vải thật                | Theo ảnh chụp, vẫn cần chỉnh màu đúng          |
| Hiện trạng      | `ProductViewer3D`, bản vest đang làm, chưa merge | Chưa có ảnh và chưa có trình xem               |

## Tài liệu trong thư mục

| File                                             | Trả lời                                                      |
| ------------------------------------------------ | ------------------------------------------------------------ |
| [photo-360-capture.md](photo-360-capture.md)     | Chụp một Bộ vest đen thế nào, cần gì, nghiệm thu ra sao      |
| [photo-360-web.md](photo-360-web.md)             | Đưa bộ ảnh lên trang chi tiết: dung lượng, lưu trữ, thao tác |
| [real-suit-model.md](real-suit-model.md)         | Các cách có model 3D giống Bộ vest thật                      |
| [trial-image-sources.md](trial-image-sources.md) | Hình tạm để thử trình xem khi chưa chụp được, giấy phép      |

Kỹ thuật 3D chung đã có ở [thư mục `3d/`](../3d/viewer-brief.md): [brief gửi người dựng](../3d/vest-asset-brief.md), [tham chiếu mã nguồn](../3d/references.md), [hướng dẫn học Three.js](../3d/threejs-learning-guide.md).

## Phạm vi lần thử đầu

- Một Bộ vest cổ điển màu đen của cửa hàng. Đây cũng là mẫu mà [brief asset](../3d/vest-asset-brief.md#phần-chờ-cửa-hàng) đang chờ, nên chụp Ảnh 360° và chụp ảnh cho brief trong cùng một buổi.
- Xoay ngang và phóng to. Không có AR, thử đồ ảo hay xoay lên xuống.
- Vị trí (chốt với người dùng 2026-12-25): mục đầu tiên của phần ảnh, sau khung 3D. Chỉ tải bộ ảnh khi người mua chạm vào. Ảnh tĩnh đầu tiên vẫn là LCP.
- 36 khung hình mỗi vòng, mỗi bước 10° (chốt với người dùng 2026-12-25).
- Dùng thiết bị sẵn có và công cụ miễn phí.
- Ghi lại số giờ chụp, số giờ xử lý ảnh và tiền phát sinh, để biết có nhân ra nhiều mẫu được không.

## Các bước

Chưa có thiết bị và Bộ vest để chụp (2026-12-25), nên thử trình xem bằng hình tạm trước.

1. (Xong 2026-12-25) **Tạo bộ khung hình tạm** từ [model đã chọn](trial-image-sources.md#kết-luận), chỉ dùng nội bộ.
2. (Xong 2026-12-25) **Làm bản thử trình xem**, [kết quả](trial-image-sources.md#kết-quả-lần-thử-2026-12-25). Chọn 36 khung hình.
3. **Tập chụp** bằng một áo tối màu bất kỳ khi có thiết bị. Vài góc là đủ, chưa cần trọn vòng. Mục tiêu là tìm được ánh sáng thấy rõ thớ vải đen và giữ khung hình không rung.
4. **Chụp Bộ vest của cửa hàng** theo [checklist](photo-360-capture.md#checklist-buổi-chụp), kèm ảnh và số đo cho brief. Thay bộ tạm, đo lại dung lượng.
5. **Viết Ticket** để đưa trình xem lên trang chi tiết, với các con số đo từ ảnh thật.
6. **Quyết định có nhân rộng không** dựa trên thời gian và chi phí đã ghi.

Không viết thêm code trước bước 4 (chốt với người dùng 2026-12-25), vì phần còn thiếu là ảnh thật.

Chưa cần sửa Backend trước bước 6. Lý do ở [mục lưu trữ](photo-360-web.md#lưu-bộ-ảnh-ở-đâu).

## Câu hỏi còn mở và chưa xác minh

- Cửa hàng có cho mượn Bộ vest cổ điển màu đen không, và khi nào?
- Có sẵn ma-nơ-canh vừa cỡ áo, đế xoay, chân máy và đèn không?
- Chưa có số liệu nào cho thấy Ảnh 360° giúp cửa hàng này có thêm yêu cầu tư vấn.
