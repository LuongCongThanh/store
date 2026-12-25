# Hợp đồng visual storefront

Owner: maintainer; đối chiếu CSS, root layout, homepage, login, header và 3D ngày 07/12/2026. Đây là narrative design contract; giá trị chính xác nằm trong `src/styles/theme.css`, `preset.css`, `login.css`. Không chép token số sang tài liệu để tạo nguồn thứ hai.

## Ý đồ và hierarchy

ANTIGRAVITY.STORE là cửa hàng thời trang Việt Nam có cảm giác bình tĩnh, đáng tin, ưu tiên ảnh và quyết định mua hàng rõ ràng. Tham khảo editorial commerce, không sao chép Nike identity/copy/assets. Nội dung, hierarchy và khả năng dùng quan trọng hơn decoration.

Be Vietnam Pro là font body/display, tải từ next/font ở root layout với subsets latin/vietnamese và font swap. Dùng type roles/token hiện có, cân nhắc dấu tiếng Việt và chuỗi tiếng Anh dài; không dùng chữ display làm body. Primary action rõ, secondary action ít cạnh tranh; giữ focus/disabled/loading semantics.

Nền paper/ink và warm neutrals tạo bề mặt. Brand red dành cho price/sale/promo, không navigation hoặc CTA tổng quát; trust blue cho ngữ cảnh tin cậy và action phù hợp. Primary CTA dùng semantic primary theo component, không mặc định tô đỏ mọi nút. Giá trị OKLCH/palette, radius, container breakpoint, spacing và typography theo CSS; base radius hiện 0.5rem nhưng component có thể dùng shape chủ ý riêng.

Dark mode đổi cả surface/text/border/accent/contrast qua semantic tokens, không chỉ đảo nút đen thành trắng. Root ThemeProvider mặc định light, system tự động tắt; không mô tả mọi route đã có switch UI. Hero/WebGL đọc token thay hardcode màu. Không đổi locked palette vì một comp riêng.

## Composition đang ship

Homepage route `src/app/[locale]/(shop)/home/page.tsx` theo [Trang chủ atelier](docs/canonical/business/atelier-home.md). Nội dung là DOM và ảnh tĩnh; trên desktop đủ mạnh, scene vải 3D chạy phía sau, và chuyển động theo cuộn dùng GSAP + Lenis ([chuyển động và 3D](docs/canonical/business/atelier-home.md#chuyển-động-và-3d-của-trang-mới)):

1. Mở màn (`#opening`): một ảnh, `h1` về Bộ vest May đo, "Khám phá may đo" (tới `#tailoring-process`) và "Mua hàng có sẵn" (tới `/products`). Không carousel, không autoplay.
2. Vải & màu (`#fabrics`): giới thiệu chung, không tên hay thông số vải; chip Màu minh họa.
3. Kiểu vest (`#styles`): chỉ các kiểu thợ đã xác nhận, slide do khách điều khiển, mỗi thẻ dẫn tới `#tailoring-process`; chưa có kiểu nào thì giữ chỗ bằng ảnh tĩnh và ghi chú.
4. Quy trình may đo (`#tailoring-process`): Tư vấn → Đo → Thử nháp → Thử hoàn thiện → Giao, chỉnh miễn phí 30 ngày sau giao; ghim trên desktop.
5. Hàng có sẵn (`#ready-to-wear`): danh mục và sản phẩm mới nhất từ catalog thật, SSR prefetch; sản phẩm mới là slide.
6. Liên hệ, newsletter (`#contact`): liên hệ ghi rõ chờ cửa hàng cung cấp; form đăng ký nhận tin.

Ảnh trong `public/images/atelier/` là ảnh tạm, chờ ảnh thật của cửa hàng (`CREDITS.md`). Flash Sale, Best Sellers, Testimonials và "Vì sao chọn chúng tôi" không render. Không tự tạo discount, stock, review/testimonial hoặc trust claim thiếu căn cứ. CMS/gateway/email thật chỉ được tuyên bố khi có integration evidence. Header và navigation nằm ở `src/shared/components` và `src/shared/hooks` (ngoại lệ shop chrome của [ADR 0003](docs/canonical/adr/0003-route-local-screen-code.md)), footer ở `src/shared/components`; không đưa vào home feature chỉ để khớp comp.

PLP ưu tiên scan ảnh/giá và filter/sort rõ; mobile filter không che mất context hoặc làm khó đóng. PDP ưu tiên ảnh, variant, giá và availability từ API. Out-of-stock/loading/error/empty phải có hierarchy và thông báo riêng; UI không tính nghiệp vụ để bù transport thiếu.

## Login và responsive

Login dùng `src/styles/login.css` cùng implementation auth: giữ visual storefront, responsive composition và form readability. Các mô tả sync login admin/CMS/packages trước đây là provenance lịch sử, không phải bằng chứng ba repo hiện đồng bộ. Không nhập lại shared-package theme vào app root.

Desktop có khoảng thở cho ảnh; mobile ưu tiên nội dung, target size và bàn phím. Giữ container/section rhythm được đặt tên trong theme, tránh padding đồng loạt làm mất phân cấp. Card ảnh không thay thế accessible link/control. Loading cục bộ không phủ toàn trang cho một mutation nhỏ; toast và inline feedback không lặp.

## Commerce interaction checks

Navigation nhóm category theo cách người mua khám phá, không theo cấu trúc database. Mega menu chỉ dùng khi hierarchy và label đủ rõ; mobile cần drill-down, back, close và touch target dễ dùng. Search giữ query, loading, empty và error rõ ràng; không giả định autocomplete khi chưa có data. Filter, sort và page nằm trong URL để chia sẻ và dùng back/forward; mobile filter có apply/reset/count và trả focus đúng chỗ.

Product card ưu tiên ảnh nhất quán, tên, giá và variant; không cạnh tranh bằng badge hoặc urgency giả. Giá gạch, discount, stock, shipping, return, payment và trust claim chỉ hiển thị khi có nguồn xác thực. PDP cho biết lý do action disabled và không báo thành công trước server. Kiểm tên dài, thiếu ảnh, hết hàng, lỗi có thể xử lý, semantic control, keyboard, alt, contrast và touch target. Motion/3D chỉ nâng cấp; nội dung, CTA và hành vi mua hàng vẫn đầy đủ khi ảnh, canvas hoặc animation thất bại.

## Motion, accessibility và review

Motion giải thích hierarchy/continuity hoặc phản hồi thao tác; dùng Framer Motion hiện có cho chuyển động giao diện; chuyển động theo cuộn ở các trang có scene dùng GSAP ScrollTrigger và cuộn trơn Lenis theo [ADR 0009](docs/canonical/adr/0009-scroll-motion-gsap-and-lenis.md), các trang khác giữ cuộn gốc. Root MotionConfig reducedMotion=user; từng interaction vẫn cần kiểm reduced motion, focus/keyboard, semantic control, alt và contrast. Không scroll-jacking hoặc ép autoplay media.

3D đang có ở hai chỗ. Trang chủ: trên desktop ≥ 1024 px có pointer chính xác, một scene vải trừu tượng nằm phía sau và đổi theo scroll qua phần 1–4; mobile, reduced motion và máy yếu giữ trang DOM với ảnh tĩnh. PDP của sản phẩm thuộc danh mục Bộ vest: gallery mở bằng áo vest 3D minh họa dựng bằng code (`ProductViewer3D`) trên mọi máy có WebGL2, ảnh là phần phụ và vẫn là LCP; máy không có WebGL2 và sản phẩm khác vest chỉ thấy ảnh ([Trình thiết kế 3D](docs/canonical/business/product-3d-viewer.md)). Trên điện thoại, tên, giá và nút mua đứng ngay dưới ảnh, trước bảng thiết kế. Đã quyết định nhưng chưa làm ([ADR 0008](docs/canonical/adr/0008-3d-is-the-main-storefront-experience.md#trạng-thái-triển-khai)): Trình thiết kế 3D tự tải trên PDP desktop (Ticket 75), scene sau phần đầu trang danh sách (Ticket 77) và sau trang nội dung (chưa có trang). Không coi phần chưa làm là hành vi hiện tại. [Architecture](docs/canonical/architecture/README.md#3d-trong-storefront) sở hữu gate, disposal, shader pitfalls và baseline LCP. Scene là enhancement pixel, DOM giữ commerce/ARIA/focus; failure không chặn mua hàng. 3D là trải nghiệm chính theo [ADR 0008](docs/canonical/adr/0008-3d-is-the-main-storefront-experience.md); cách tải Trình thiết kế 3D ở [Trình thiết kế 3D](docs/canonical/business/product-3d-viewer.md#thời-điểm-tải). Không phát tán 3D sang grid/filter/cart/wishlist/auth/checkout/tài khoản/đơn hàng; surface khác cần quyết định riêng. [ADR 0006](docs/canonical/adr/0006-home-scroll-driven-3d-page.md) là quyết định cách dựng scene: cuộn cửa sổ (Lenis theo ADR 0009, không khung cuộn riêng), không kéo xoay, chữ và CTA luôn là DOM đọc được trên nền scene ở cả theme sáng lẫn tối.

Khi sửa UI đọc [workflow](docs/agents/ui-workflow.md), inspect route/data/messages, xác định desktop/mobile và loading/empty/error/unavailable/reduced-motion, rồi kiểm browser với viewport/state cụ thể. Pattern mới không tự đổi contract đã chấp nhận.
