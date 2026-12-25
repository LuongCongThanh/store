# Storefront

Thuật ngữ nghiệp vụ dùng trong cửa hàng trực tuyến.

## Ngôn ngữ nghiệp vụ

### Danh mục atelier

**Hàng có sẵn**

Sản phẩm cửa hàng có sẵn để bán theo các lựa chọn màu và size xác định.
_Tránh_: may đo (khi nói về sản phẩm có sẵn)

**May đo**

Hình thức làm trang phục riêng cho người mua: thợ cắt rập riêng theo số đo của người đó và các lựa chọn đã thống nhất với cửa hàng, qua các lần thử. May đo áp dụng cho cả nam và nữ.
_Tránh_: hàng có sẵn, sửa từ size chuẩn, bespoke, made-to-measure (trong văn bản tiếng Việt)

**Số đo**

Các kích thước cơ thể của một người mua do thợ của cửa hàng đo, dùng để cắt rập may đo.
_Tránh_: size (size chỉ dùng cho hàng có sẵn)

**Bộ vest**

Áo vest và quần âu may cùng một loại vải. Người mua có thể chọn thêm gile để thành bộ ba món.
_Tránh_: suit (trong văn bản tiếng Việt), com-lê

**Áo vest**

Áo khoác có ve, mặc ngoài trong bộ vest. Có thể được may đo riêng, không kèm quần.
_Tránh_: vest (khi chỉ nói về cái áo), blazer

**Gile**

Áo không tay mặc giữa sơ mi và áo vest. Là món thêm của bộ vest hoặc được may riêng.
_Tránh_: áo ghi-lê, waistcoat (trong văn bản tiếng Việt)

**Lần thử**

Buổi người mua mặc thử món may đo đang làm để thợ chỉnh. Gồm thử nháp (món mới khâu lược) và thử hoàn thiện (món gần xong).
_Tránh_: fitting (trong văn bản tiếng Việt)

**Phom**

Độ rộng tổng thể của trang phục so với cơ thể, gồm ba kiểu: Ôm, Vừa, Rộng. Với hàng có sẵn, mỗi phom là một sản phẩm riêng; với may đo, người mua chọn phom và thợ quyết định số cm cụ thể.
_Tránh_: fit, dáng (khi nói về độ rộng), size

**Kiểu vest**

Kiểu cắt may của áo vest, quyết định dáng nhìn tổng thể như cổ áo, vai, hàng khuy và độ dài, ví dụ cổ điển, cổ trụ hoặc hai hàng khuy. Người mua chọn một Kiểu vest khi đặt May đo. Không gồm độ rộng (đó là Phom).
_Tránh_: phong cách, style (khi nói về kiểu cắt may)

**Người mẫu 3D**

Hình người dựng sẵn, giống nhau cho mọi người mua, mặc bộ vest trong Trình thiết kế 3D. Không mô phỏng cơ thể của một người mua cụ thể.
_Tránh_: ma-nơ-canh, avatar (trong văn bản tiếng Việt)

**Trình thiết kế 3D**

Khung 3D trên trang chi tiết sản phẩm, nơi người mua chọn lựa chọn của Bộ vest và thấy Người mẫu 3D mặc bộ đó đổi theo, cho xoay và zoom để xem tổng thể trước khi yêu cầu tư vấn. Khác scene vải theo scroll ở trang chủ và các trang nội dung.
_Tránh_: Trình xem 3D (tên cũ), viewer, configurator (khi nói về khung 3D của cửa hàng)

**Ảnh 360°**

Bộ ảnh chụp một mẫu thật từ nhiều góc cách đều quanh một vòng, cho người mua kéo để xem mẫu từ mọi phía. Là ảnh của đúng mẫu đã chụp nên không đổi theo lựa chọn, khác Trình thiết kế 3D.
_Tránh_: ảnh 3D, spin, video xoay

**Màu minh họa**

Màu dùng để người mua tham khảo thiết kế khi chưa có mẫu vải thật được đối chiếu. Không đại diện cho một vải cửa hàng xác nhận có thể cung cấp.
_Tránh_: mã vải, vải có sẵn (khi nói về màu tham khảo)

**Quần âu**

Quần may theo kiểu đi cùng bộ vest, có thể là hàng có sẵn hoặc may đo.
_Tránh_: quần tây

**Phong cách**

Định hướng thẩm mỹ dùng để tuyển chọn mẫu và gợi ý phối đồ, như vintage, hiện đại hoặc trẻ trung. Một phong cách có thể bao gồm nhiều phom, màu và chất vải.
_Tránh_: cấu hình may (khi nói về định hướng thẩm mỹ)

### Định danh

Cùng nghĩa với `be-demo/GLOSSARY.md`.

**Người mua** (`Buyer`)

Người đặt đơn trên Storefront. Từ ADR 0027 của be-demo, mọi Người mua là Khách hàng đã đăng nhập; "Người mua" dùng khi nói về vai trò mua hàng, "Khách hàng" khi nói về Tài khoản.
_Tránh_: user, khách (chung chung)

**Khách vãng lai** (`Guest`)

Đã bỏ theo ADR 0027 của be-demo: không còn mua hàng không cần Tài khoản. Giữ mục này để đọc được tài liệu và code cũ; không dùng cho tính năng mới.
_Tránh_: anonymous user, khách lẻ

**Người chưa đăng nhập** (`Visitor`)

Người dùng Storefront chưa đăng nhập; chỉ xem, tìm và lọc Sản phẩm.
_Tránh_: Khách vãng lai, guest

**Khách hàng** (`Customer`)

Người mua có Tài khoản đã đăng ký.
_Tránh_: user, member, thành viên

### Trả hàng

**Đã ghi nhận yêu cầu trả hàng** (`RETURN_REQUESTED`)

Yêu cầu trả cả đơn của khách đã được ghi nhận. Nếu yêu cầu được duyệt, đơn vẫn ở trạng thái này cho đến khi việc trả hàng hoàn tất.

**Đã trả hàng** (`RETURNED`)

Cửa hàng đã nhận và kiểm tra đủ hàng của toàn bộ đơn. Tiến độ hoàn tiền, nếu có, được theo dõi riêng.

**Yêu cầu trả hàng bị từ chối**

Kết quả xử lý của một yêu cầu trả hàng. Đơn trở về trạng thái **Đã giao** (`DELIVERED`) và kết quả từ chối vẫn xuất hiện trong chi tiết đơn.

**Thời hạn yêu cầu trả hàng**

Bảy ngày tính từ lần giao đơn ban đầu. Trong thời hạn này, khách có thể gửi yêu cầu mới sau khi yêu cầu trước bị từ chối, với tối đa một yêu cầu đang xử lý cho mỗi đơn.
