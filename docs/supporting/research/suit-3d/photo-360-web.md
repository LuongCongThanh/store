# Đưa Ảnh 360° lên trang chi tiết

> **Tài liệu bổ trợ**: chỉ tham khảo, không phải luật.

- Ngày khảo sát: 2026-12-25, đọc source, chưa chạy hay đo
- Trạng thái: Đang mở
- Quyết định ở: chưa có Ticket. Bối cảnh ở [README](README.md)

## Điều source hiện tại quyết định

| Source                               | Hiện trạng                                                      | Hệ quả                                                   |
| ------------------------------------ | --------------------------------------------------------------- | -------------------------------------------------------- |
| `ProductGallery.tsx`                 | Có hai chế độ xem `model` và `photos`, mỗi ảnh là một thumbnail | Đưa 36 khung hình vào danh sách ảnh sẽ sinh 36 thumbnail |
| `ProductGallery.tsx`                 | Vuốt ngang ở phần ảnh là chuyển sang ảnh khác                   | Kéo để xoay phải thay thao tác vuốt khi đang ở Ảnh 360°  |
| Backend `ProductImage`               | Mỗi dòng là một ảnh độc lập, có `colorId` và `sortOrder`        | Chưa có cách nói "36 ảnh này là một bộ"                  |
| Backend `product-image.constants.ts` | Nhận JPEG, PNG, WebP, tối đa 5 MB mỗi ảnh, tên file là UUID     | Không suy được URL khung hình từ số thứ tự               |

`ProductGallery.tsx` đang có thay đổi chưa commit vào ngày khảo sát. Kiểm lại khi viết Ticket.

## Ngân sách đề xuất

Số trong mục này là phép tính từ giả định, chưa phải số đo.

| Phương án | Ảnh mỗi khung | Tổng tải, nếu 60 KB mỗi tấm | Bộ nhớ khi giải nén hết |
| --------- | ------------- | --------------------------: | ----------------------: |
| 24 tấm    | 800 × 1000    |                      1,4 MB |                   77 MB |
| 36 tấm    | 800 × 1000    |                      2,2 MB |                  115 MB |
| 36 tấm    | 1200 × 1500   |                     Lớn hơn |                  259 MB |
| 72 tấm    | 800 × 1000    |                      4,3 MB |                  230 MB |

- Bộ nhớ tính bằng rộng × cao × 4 byte × số tấm. Trình duyệt có thể tự bỏ bớt ảnh đã giải nén, nên đây là mức trần. File nhỏ không có nghĩa là nhẹ máy.
- WebRotate 360 [khuyên giữ mỗi bộ dưới 20 MB](https://www.webrotate360.com/blog/2024/how-many-images-do-i-need-for-a-360-product-view.aspx). Mức đó quá rộng cho trang này, vì model 3D chỉ được [2 MB ở lần xem đầu](../3d/vest-asset-brief.md#ngân-sách-dung-lượng).

**Đề xuất:** 800 × 1000, 36 tấm (đã chọn 2026-12-25), tối đa 2 MB mỗi bộ, tức mỗi tấm dưới khoảng 55 KB. Khi người mua phóng to, chỉ tải bản lớn của khung hình đang xem.

## Cách tải

1. Vào trang không tải gì của Ảnh 360°. Khung 3D và ảnh LCP giữ nguyên thứ tự hiện nay.
2. Phần ảnh hiện tấm chính diện kèm nhãn "Kéo để xoay". Tấm này dùng như ảnh thường.
3. Người mua bắt đầu xoay thì mới tải bộ ảnh. Với cảm ứng, chờ tới khi ngón tay kéo ngang, vì chạm có thể chỉ để cuộn trang. Thứ tự tải: trước tiên các tấm cách đều nhau (ví dụ 8 tấm), sau đó lấp phần còn lại. Nhờ vậy xoay được sớm dù chưa mượt.
4. Tấm nào chưa có thì hiện tấm gần nhất đã tải, không để khung trống.
5. Mạng lỗi thì giữ tấm chính diện và có nút thử lại.

## Thao tác và truy cập

- Theo cùng quy ước với khung 3D: kéo ngang để xoay, kéo dọc vẫn cuộn trang, phím mũi tên trên `role="slider"`, hai nút xoay. Không tự xoay.
- `aria-valuetext` nói góc nhìn, ví dụ "Mặt sau, 180 độ".
- Vẫn có ảnh tĩnh trước, cạnh, sau cho người không dùng được thao tác xoay.
- Ghi rõ đây là ảnh chụp mẫu thật màu nào. Khi người mua chọn màu chưa có bộ ảnh, ẩn Ảnh 360° hoặc nói rõ ảnh là màu khác.

## Tự viết hay dùng thư viện

**Đề xuất: tự viết một component nhỏ.** Phần lõi chỉ là đổi khoảng cách kéo thành số thứ tự ảnh. Bản `ProductViewer3D` đang làm (chưa merge ngày khảo sát) đã có quy ước kéo, phím và nút để dùng lại. Thư viện ngoài thêm dependency mà vẫn phải chỉnh lại truy cập và cách tải.

Không cần three.js để xem Ảnh 360°, nên máy không có WebGL2 vẫn dùng được.

## Lưu bộ ảnh ở đâu

| Cách                                     | Lợi                                                | Hại                                              | Dùng khi       |
| ---------------------------------------- | -------------------------------------------------- | ------------------------------------------------ | -------------- |
| File tĩnh trong `public/` của Storefront | Không sửa Backend hay CMS, tên file theo số thứ tự | Mỗi bộ ảnh là một lần deploy, làm repo nặng thêm | Lần thử đầu    |
| Cloudinary, thêm khái niệm "bộ ảnh"      | Quản lý qua CMS, có CDN                            | Phải sửa schema, API, CMS và API contract        | Khi nhân rộng  |
| Dồn vào `ProductImage` hiện tại          | Ít sửa nhất                                        | Tràn thumbnail, dễ lẫn khung hình với ảnh thường | Không nên dùng |

Lần thử đầu dùng file tĩnh cho đúng một sản phẩm. Có Ticket riêng cho schema khi đã quyết định nhân rộng.

Khi dùng file tĩnh, xuất sẵn đúng kích thước và không đưa từng tấm qua bộ tối ưu ảnh của Next.js. Nếu không, server phải tạo lại hàng chục ảnh ở lần xem đầu.

### Hạn mức Cloudinary

Gói miễn phí có [25 credit mỗi tháng](https://cloudinary.com/documentation/billing_and_plans). Một credit là 1.000 lần biến đổi ảnh, hoặc 1 GB lưu trữ, hoặc 1 GB băng thông ảnh.

- Một bộ 36 tấm ở hai kích thước tạo 72 lần biến đổi, tức 0,072 credit. URL đã biến đổi và lưu lại không tính lần nữa.
- Mỗi lượt tải đủ bộ 2,2 MB thì 1 GB phục vụ được khoảng 450 lượt. **Băng thông là phần tốn nhất**, thêm một lý do để chỉ tải khi người mua chạm vào.
- Vượt hạn mức thì Cloudinary gửi cảnh báo trước. Nếu không nâng gói, tài khoản cuối cùng bị khóa. Khi đó mọi ảnh sản phẩm cùng tài khoản đều có thể mất, không riêng Ảnh 360°.

## Tiêu chí nghiệm thu đề xuất cho Ticket

- [ ] LCP của trang chi tiết không chậm hơn trước khi thêm.
- [ ] Không có request khung hình nào trước khi người mua chạm vào.
- [ ] Tổng tải của một bộ không quá 2 MB.
- [ ] Xoay được bằng chuột, cảm ứng, bàn phím và nút. Kéo dọc trên điện thoại vẫn cuộn trang.
- [ ] Mạng chậm hoặc mất mạng giữa chừng không để khung trống.
- [ ] Chạy ổn trên một điện thoại tầm trung thật, ghi tên máy trong report.

## Câu hỏi còn mở và chưa xác minh

- 60 KB mỗi tấm là giả định. Phải đo sau khi có ảnh thật, vì thớ vải làm ảnh khó nén.
- Service worker có thể lưu khung hình vào cache ảnh chung và đẩy ảnh sản phẩm khác ra. Cần xem `src/pwa/runtime-caching.ts` khi viết Ticket.
- Có tải bộ ảnh khi người mua bật tiết kiệm dữ liệu không?
