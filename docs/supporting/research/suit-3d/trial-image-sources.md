# Nguồn hình tạm để thử trình xem Ảnh 360°

> **Tài liệu bổ trợ**: chỉ tham khảo, không phải luật.

- Ngày khảo sát: 2026-12-25
- Trạng thái: Đang mở, đã có bộ render và trang thử, đã chọn 36 khung hình
- Quyết định ở: chưa có. Bối cảnh ở [README](README.md)

Cửa hàng chưa có thiết bị và Bộ vest để chụp. File này ghi nguồn hình tạm để làm và đo trình xem trước.

## Kết luận

- Tìm trên web ngày 2026-12-25 không thấy bộ ảnh xoay Bộ vest nào có giấy phép tự do. Ảnh kho như Pexels là từng tấm rời, khác người, khác áo và khác ánh sáng, nên không ghép thành một vòng xoay được.
- Có model 3D Bộ vest với giấy phép CC BY. Render model đó từ 72 góc cách đều sẽ được một bộ khung hình đúng cấu trúc của Ảnh 360°.
- Bộ render chỉ để **thử nội bộ**. Nó không phải ảnh chụp mẫu thật nên không phải Ảnh 360° theo [GLOSSARY](../../../../GLOSSARY.md), và không đăng như sản phẩm của cửa hàng.

## Model đã xem

Giấy phép và số mặt lấy từ API của Sketchfab ngày khảo sát. Hình dáng chỉ xem qua một ảnh thu nhỏ. Kiểm lại giấy phép trên trang model lúc tải.

| Model                                                                                                                    | Tác giả           |  Số mặt | Nhận xét                                                                |
| ------------------------------------------------------------------------------------------------------------------------ | ----------------- | ------: | ----------------------------------------------------------------------- |
| [Man Black Business Suit](https://sketchfab.com/3d-models/man-black-business-suit-7a669a06fb954d459985ccaa98672177)      | Style3D CG        | 663 736 | **Chọn.** Vest đen, sơ mi, cà vạt, quần âu, không có người mặc          |
| [Men's Two Piece Suit](https://sketchfab.com/3d-models/mens-two-piece-suit-8cafbab7a73e4fb7966a00659a4e31ef)             | DineshThennarasan |   9 170 | Dự phòng: trọn bộ, rất nhẹ, ít chi tiết                                 |
| [Black business suit set](https://sketchfab.com/3d-models/black-business-suit-set-3d61d6d1a6bc400898709f0a92ac9105)      | Style3D CG        | 836 530 | Hai hàng khuy, đi với váy                                               |
| [Men's Formal Suit 3D Model](https://sketchfab.com/3d-models/mens-formal-suit-3d-model-f0ac03cbbbf2414aaa41ee59362d2e31) | black2.o          | 796 534 | Tạo bằng AI, chỉ có áo, không có texture                                |
| [Mannequin With Suit](https://sketchfab.com/3d-models/mannequin-with-suit-07aa112ed4be43f8ace4e1b0cb30e2f5)              | kg007             | 283 437 | Loại: tác giả ghi phần vest lấy từ model của người khác, nguồn không rõ |

## Điều kiện dùng

[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) cho phép dùng và sửa, kể cả thương mại, nếu ghi tên tác giả, link giấy phép và nói đã sửa gì. Dòng ghi nguồn đề xuất:

> "Man Black Business Suit" của Style3D CG (Sketchfab), CC BY 4.0, đã render thành ảnh tĩnh.

Đặt dòng này trong file `CREDITS.md` cạnh bộ khung hình.

## Cách tạo bộ khung hình thử

1. Đăng nhập Sketchfab, tải model đã chọn ở định dạng glTF hoặc GLB. Sketchfab yêu cầu tài khoản để tải.
2. Render bằng three.js đã có trong repo: máy quay đứng yên, model xoay 5° mỗi bước, ánh sáng cố định, nền phẳng, khung 4:5.
3. Xuất 72 tấm theo tên `000.webp` tới `355.webp`, cùng [quy ước tên với ảnh chụp](photo-360-capture.md#xử-lý-ảnh). Ảnh thật chỉ có 36 tấm nên trang thử chạy được ở mức 36, không chạy được 24 và 72.
4. Dùng bộ này để làm trình xem và so 24 với 36 khung hình.

## Bộ render trả lời được gì

| Trả lời được                             | Không trả lời được                                         |
| ---------------------------------------- | ---------------------------------------------------------- |
| Kéo, phím, nút và cuộn trang có ổn không | Vải và đường may của cửa hàng trông thế nào                |
| 24 khung hình có giật quá không          | Dung lượng ảnh chụp thật, vì ảnh render sạch và dễ nén hơn |
| Thứ tự tải và khi mạng lỗi               | Công chụp và công xử lý ảnh                                |

## Kết quả lần thử 2026-12-25

Trang thử nằm ngoài repo, ở `suit-360-trial/` cạnh thư mục `test/` của workspace. Chạy `node serve.mjs`, thêm `--lan` để điện thoại cùng Wi-Fi mở được.

| Số khung hình | Dung lượng ở 800 × 1000 |
| ------------: | ----------------------: |
|            24 |                  179 KB |
|            36 |                  268 KB |
|            72 |                  537 KB |

- Trung bình khoảng 7,5 KB mỗi tấm, vì hình render mịn và nền phẳng. **Không dùng số này để đặt ngân sách cho ảnh chụp**, vẫn phải đo lại với ảnh thật.
- Chromium giả lập mạng 1,6 Mbps, trễ 150 ms, bộ 36 tấm: khoảng 0,75 giây có 8 góc đầu để xoay, khoảng 2 giây tải đủ.
- Chromium giả lập Pixel 7: vuốt ngang xoay, vuốt dọc cuộn trang và không tải khung hình nào.
- Lỗi mạng giữa chừng: hiện góc gần nhất đã tải, bấm "Thử lại" thì tải tiếp phần thiếu.
- Bài học cho trình xem thật: với cảm ứng, chỉ bắt đầu tải khi ngón tay đã kéo ngang. Tải ngay lúc chạm thì người chỉ cuộn trang cũng tốn dữ liệu.

## Câu hỏi còn mở và chưa xác minh

- Chưa có ghi nhận nào về tên máy và cảm giác xoay trên điện thoại thật. Kiểm lại ở mức 36 khi có ảnh chụp.

- Model hiển thị đủ mặt trước, bên và lưng. Có một vệt sáng nhỏ ở cổ sau. Chưa xem kỹ lót áo.
- Model này có thể làm bản minh họa đẹp hơn cho khung 3D hay không là câu hỏi riêng. Khoảng 3/4 số đỉnh nằm ở 15 chiếc cúc, nên giảm nhẹ không khó như số mặt gợi ý. Nhưng áo, gile và quần dùng chung một vật liệu nên khó đổi vải từng phần, và đây vẫn không phải mẫu của cửa hàng.
