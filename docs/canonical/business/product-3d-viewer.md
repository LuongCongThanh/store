# Trình thiết kế 3D trên trang chi tiết

> **Tài liệu chính thống**: phải tuân theo khi viết code và xây tính năng.

Quyết định sản phẩm cho Trình thiết kế 3D, chốt với người dùng ngày 2026-12-03, 2026-12-04 và 2026-12-05. Từ 2026-12-05, 3D là trải nghiệm chính của Storefront theo [ADR 0008](../adr/0008-3d-is-the-main-storefront-experience.md); Trình thiết kế 3D thay cho Trình xem 3D trước đây. Lý do, ước lượng chi phí và câu hỏi còn mở ở [brief Trình thiết kế 3D](../../supporting/research/3d/viewer-brief.md); bằng chứng source ở [tham chiếu 3D](../../supporting/research/3d/references.md). Scene vải theo scroll của trang chủ và các trang nội dung là surface khác, theo [ADR 0006](../adr/0006-home-scroll-driven-3d-page.md), ADR 0008 và [Trang chủ atelier](atelier-home.md). Thuật ngữ theo [GLOSSARY](../../../GLOSSARY.md).

## Phạm vi

- Chỉ hiện Trình thiết kế 3D khi có model đúng mẫu; sản phẩm khác dùng ảnh. Tới khi có model đó, PDP của sản phẩm thuộc danh mục Bộ vest (slug `bo-vest`, kể cả danh mục con) hiện [Mô hình vest minh họa](#mô-hình-vest-minh-họa); túi, giày, sơ mi và sản phẩm khác chỉ có ảnh. Ngày 2026-12-25 người dùng đổi quyết định trước đó (mọi PDP đều hiện mô hình) sau khi thấy catalog thật có túi, giày, thắt lưng. Khi Backend trả `garmentType`, dùng trường đó thay cho slug danh mục.
- Với sản phẩm vest, 3D là khung mặc định của gallery trên mọi máy có WebGL2, ảnh là phần phụ (nút "Xem ảnh" và thumbnail); máy không có WebGL2 chỉ thấy ảnh (mục [Thời điểm tải](#thời-điểm-tải)).
- Danh mục, giỏ hàng, checkout, tài khoản và đơn hàng giữ tương tác DOM theo [DESIGN.md](../../../DESIGN.md).
- Code đặt trong `products/_lib/components/detail/`.

## Hiển thị

- Một Người mẫu 3D nam dựng sẵn, giống nhau cho mọi người mua, đứng yên tự nhiên; mặc áo vest + quần âu, gile khi chọn; sơ mi trắng và giày đen cố định. Người mẫu nữ và cà vạt để sau. Không mô phỏng cơ thể, độ vừa, hay tự phối mọi sản phẩm.
- Người mua chọn lựa chọn trong bảng DOM; Người mẫu 3D đổi theo để người mua xem tổng thể bộ vest trước khi yêu cầu tư vấn. Xoay và zoom trên canvas.
- Mặc định Người mẫu 3D mặc vest màu đen, Kiểu vest cổ điển. Chọn màu vải hoặc Kiểu vest thì Người mẫu 3D đổi ngay theo lựa chọn.
- Không tự xoay. Lần đầu 3D hiện, có gợi ý ngắn "Kéo để xoay"; gợi ý tắt sau lần kéo đầu tiên hoặc khi người mua đóng nó.
- Lựa chọn lên 3D theo đợt. Lựa chọn chưa lên 3D hiện bằng ảnh và ghi rõ model chưa đổi theo lựa chọn đó.

  | Đợt | Lựa chọn trên 3D      | Cách đổi                                                                                               |
  | --- | --------------------- | ------------------------------------------------------------------------------------------------------ |
  | 1   | Vải và màu, Kiểu vest | Vải: đổi texture/màu trên model, texture lấy từ dữ liệu vải. Kiểu vest: một model mỗi kiểu, ở phom Vừa |
  | 2   | Kiểu ve               | Đổi riêng mesh phần ve, chỉ ở Kiểu vest có ve                                                          |
  | 3   | Phom                  | Một model cho mỗi Kiểu vest × Phom                                                                     |

- Nếu báo giá dựng đủ các Kiểu vest quá cao, đợt 1 chỉ dựng kiểu cổ điển (mặc định); kiểu khác hiện bằng ảnh rồi lên 3D dần. Danh sách Kiểu vest theo [May đo](tailoring.md#kiểu-vest).

- Nhóm tuỳ chọn theo [May đo](tailoring.md#tuỳ-chọn-giá-và-thanh-toán).
- Trình thiết kế 3D nằm ngay trong gallery, không mở modal. Có nút "Quay về ảnh".
- Bảng lựa chọn, size và CTA nằm ngoài canvas, trong DOM, cạnh gallery trên desktop. Trình thiết kế 3D lỗi không chặn việc mua hay yêu cầu tư vấn.

## Thời điểm tải

Chốt lại với người dùng ngày 2026-12-25: 3D là khung mặc định, ảnh là phần phụ.

| Máy             | Hành vi                                                                                                                                  |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Vest, có WebGL2 | Ảnh đầu render trong HTML và là LCP; sau hydrate, code 3D tải ở client và khung 3D phủ lên ảnh. Nút "Xem ảnh" và thumbnail chuyển về ảnh |
| Không có WebGL2 | Chỉ ảnh, không có nút "Xem 3D"                                                                                                           |
| Không phải vest | Chỉ ảnh, không có nút "Xem 3D" và không có bảng thiết kế                                                                                 |

- Reduced motion vẫn mở 3D vì 3D không tự xoay; mobile, mạng tiết kiệm và máy yếu chưa có gate riêng. Khi có model thật nặng vài MB, xét lại hai nhóm này (gate `useCanRender3D` của ticket 75).

- Tự tải không được làm chậm LCP hay chặn thao tác mua.
- Lần mở đầu có trạng thái chờ; lỗi có thử lại và quay về ảnh.

## Tiêu chí kỹ thuật

Áp dụng cho mọi bản triển khai. Con số cụ thể chốt khi lập plan, sau khi đo trên model thật; tới lúc đó dùng ngưỡng đề xuất trong [report ticket 73](../../supporting/plan/tasks/done/73-pdp-3d-viewer-prototype/report.md#ngưỡng-đề-xuất-cho-bản-thật).

- **Dung lượng:** đặt ngân sách dung lượng cho mỗi model; nén hình học bằng Meshopt (Draco chỉ khi tự host decoder), texture bằng KTX2. Đo trên mạng chậm trước khi chốt ngân sách.
- **Chuyển từ ảnh sang 3D:** ảnh tĩnh render từ khung hình đầu của model, cùng góc và khung, để lúc thay không nhảy hình.
- **Trạng thái:** đang tải (kèm tiến độ nếu đo được), lỗi kèm thử lại, quay về ảnh.
- **Truy cập:** nút "Xem 3D" và "Quay về ảnh" dùng được bằng bàn phím; xoay bằng phím mũi tên; tôn trọng `prefers-reduced-motion` (không tự xoay).
- **Màu vải:** ánh sáng trung tính và tone mapping cố định; mỗi model có ảnh tham chiếu thật để so màu. Sai màu vải là lỗi sản phẩm.
- **Tài nguyên GPU:** giải phóng geometry, texture và renderer khi đóng Trình thiết kế 3D hoặc rời trang.
- **Cache:** file model và texture dùng cache riêng của service worker, ưu tiên bản đã lưu, giới hạn số mục; tên file kèm phiên bản nội dung để model sửa đổi có URL mới. Không để file 3D rơi vào cache chung `others`.

## Vải và Màu minh họa

- Dùng một nhóm nhỏ vải cửa hàng thực sự cung cấp, mỗi mẫu có mã, ảnh và trạng thái nguồn hàng.
- Mỗi vải có texture riêng trong dữ liệu vải, tải khi người mua chọn; không nhúng biến thể vải vào file model (`KHR_materials_variants`), để thêm vải không phải dựng lại model.
- Khi chưa có dữ liệu, dùng Màu minh họa: đen `#1E1E21` (mặc định), navy `#243247`, xám than `#36383C`, xám vừa `#777A80`, be `#C4AF91`, nâu `#665044`, olive `#62684D`. Đây không phải mã vải hay token thiết kế; thay được dễ dàng.
- Ghi rõ "Màu minh họa — chưa đối chiếu mẫu vải thật".

## Prototype kỹ thuật

Prototype Trình xem 3D (tên cũ của Trình thiết kế 3D, [ticket 73](../../supporting/plan/tasks/done/73-pdp-3d-viewer-prototype/spec.md)) đạt mọi tiêu chí cơ chế bằng model mẫu và giữ stack R3F + three, gọi `GLTFLoader` trực tiếp thay cho `useGLTF`. Prototype không chứng minh hình dáng, vải hay hiệu năng của Bộ vest thật.

## Mô hình vest minh họa

Bản hiện tại (`vestGeometry.ts`, `ProductViewer3D.tsx`): áo vest dựng bằng hình khối three.js trong code, không có file model, không cần mạng, không vướng quyền sử dụng. Gồm thân áo vai độn, ve có khuyết và viền, cổ sau, tay áo thon, hai cúc, nắp túi hông và túi ngực. Mặc định chỉ có áo, khoảng chữ V nhìn vào lót; có thể bật sơ mi trắng và cà vạt. Vải đổi theo Màu của Variant đang chọn, mặc định Màu minh họa đen; hoạ tiết và thớ vải là texture sinh trong code (`fabricTexture.ts`).

- Chỉ hiện trên PDP của sản phẩm vest (xem trên), và luôn kèm dòng "Mô hình 3D minh họa — màu chưa đối chiếu mẫu vải thật".
- Xoay bằng kéo ngang (kéo dọc vẫn cuộn trang trên điện thoại), phím mũi tên trên thanh xoay (`role="slider"`) hoặc hai nút xoay, cùng ba nút góc nhìn Trước / Cạnh / Sau; không tự xoay; gợi ý "Kéo để xoay" tắt sau lần kéo đầu hoặc khi bấm đóng.
- Bảng "Thiết kế áo vest" (`VestDesigner.tsx`), chỉ hiện với sản phẩm vest trên máy có WebGL2. Desktop đặt bảng ngay dưới mô hình; điện thoại đặt bảng sau tên, giá và nút mua để quyết định mua vẫn ở ngay dưới ảnh. Bảng mở ở tab **Dáng áo**: Kiểu vest, Kiểu ve (chữ K, nhọn, khăn; tắt với Cổ trụ) và Phom (Ôm, Vừa, Rộng) theo [May đo](tailoring.md#kiểu-vest), mỗi lựa chọn kèm hình vẽ nét. Kiểu vest chỉ liệt kê kiểu thợ đã xác nhận (`OFFERED_VEST_STYLES` trong `vestDesign.ts`); chưa kiểu nào được xác nhận nên hiện chỉ có Cổ điển (mặc định) và nhóm Kiểu vest ẩn, URL có kiểu khác quay về Cổ điển. Chọn Hai hàng khuy khi đang ve chữ K thì chuyển sang ve nhọn. Mô hình đã dựng đủ năm kiểu (Vest Ý vai mềm, ve rộng; Hai hàng khuy 6 cúc, nẹp đè; Cổ trụ cổ đứng, 5 cúc, không ve; Vest dài thân tới giữa đùi, thu nhỏ cho vừa khung). Các tab còn lại: ve cùng vải hoặc màu tương phản (cổ trụ nhận màu này), màu lót, bốn kiểu cúc, sáu hoạ tiết (trơn, sọc chỉ, caro, ô cửa sổ, xương cá, tweed), chữ thêu trên lót (tối đa 12 ký tự), xem lót trong (cắt mặt trước) và kèm sơ mi, cà vạt. Màu ve và lót lấy từ Màu minh họa.
- Thiết kế nằm trên URL (`style`, `lapelStyle`, `fit`, `lapel`, `lining`, `buttons`, `pattern`, `monogram`, `inside`, `shirt`; giá trị mặc định không ghi), nên nút chia sẻ cạnh nút mua (nút chia sẻ duy nhất của PDP) gửi kèm thiết kế. Giá trị lạ trên URL quay về mặc định.
- Khách có thể tải ảnh vải của mình (.jpg, .png, .webp, tối đa 8 MB) để xem thử: ảnh chỉ đọc trong trình duyệt, không gửi đi, không lưu vào URL và mất khi tải lại trang.
- Đây chỉ là xem trước: không phải tuỳ chọn đặt may, không gửi kèm đơn và không đổi giá; bảng ghi rõ điều này. Khi có dữ liệu tuỳ chọn may đo thật, bảng phải đọc từ dữ liệu đó thay cho danh sách cố định.
- Viewer thử nạp model áo vest của Kiểu vest × Phom đang chọn tại `public/models/jacket-<style>-<fit>.glb` (`vestModel.ts`, tên theo brief asset). Có file thì model thay áo dựng bằng code: thiết kế áp lên mesh theo đúng tên trong brief asset (`jacket_body`, `jacket_sleeves`, `jacket_lapel`, `jacket_lining`, `jacket_buttons`, `shirt`); mesh ngoài các tên đó giữ vật liệu của file. Model được co và căn giữa theo chiều cao để vừa khung. Chưa có file, file lỗi hoặc đang tải thì vẫn hiện áo dựng bằng code, khách không thấy lỗi. Chữ thêu trên lót chưa hiện trên model, vì vị trí phụ thuộc model thật.
- Ánh sáng studio dựng trong code (`Environment` với `Lightformer`), không tải HDR từ mạng.
- Không phải Người mẫu 3D và không thay brief asset: khi có model thật, model đó thay mô hình này cho sản phẩm có model.

## Model Người mẫu 3D

Chốt 2026-12-05: ưu tiên thuê người dựng theo mẫu vest thật. Người dựng, ngân sách và giao dịch chưa chốt. Model mẫu có quyền sử dụng chỉ dùng thử kỹ thuật. [Brief asset](../../supporting/research/3d/vest-asset-brief.md) ([ticket 74](../../supporting/plan/tasks/done/74-vest-asset-brief/spec.md)) yêu cầu model sẵn sàng cho cả ba đợt: ve, thân và tay là mesh riêng có tên; ghi rõ mỗi lựa chọn vật liệu đổi những mesh nào.
