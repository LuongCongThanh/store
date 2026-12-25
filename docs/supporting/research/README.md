# Nghiên cứu

> **Tài liệu bổ trợ**: chỉ tham khảo, không phải luật.

Nghiên cứu và tài liệu học. Chỉ thành yêu cầu khi một Ticket hoặc ADR chấp nhận; quyết định đã chốt nằm ở `canonical/`, mỗi file ghi rõ ở dòng "Quyết định ở".

Mỗi file mở đầu bằng ba dòng: **Ngày khảo sát**, **Trạng thái** (_Đang mở_, _Tài liệu học_, _Đã dùng cho ticket NN_ hoặc _Lỗi thời_) và **Quyết định ở**. File kết thúc bằng một mục "Câu hỏi còn mở và chưa xác minh" khi còn điều chưa rõ.

## Next.js

| File                                                             | Nội dung                                              | Ngày       |
| ---------------------------------------------------------------- | ----------------------------------------------------- | ---------- |
| [nextjs-storefront-structure.md](nextjs-storefront-structure.md) | Tổ chức feature, server rendering, ranh giới kiểm thử | 2026-11-24 |
| [nextjs-naming-conventions.md](nextjs-naming-conventions.md)     | Tên file, folder, symbol và import                    | 2026-11-24 |

## 3D (`3d/`)

| File                                                      | Nội dung                                                                                           | Ngày       |
| --------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ---------- |
| [vest-asset-brief.md](3d/vest-asset-brief.md)             | Brief gửi người dựng model Bộ vest: phạm vi, mesh, UV, ngân sách dung lượng đo được, quyền sử dụng | 2026-12-06 |
| [viewer-brief.md](3d/viewer-brief.md)                     | Lý do sau quyết định Trình thiết kế 3D, chi phí dựng model theo tuỳ chọn, câu hỏi còn mở           | 2026-12-05 |
| [references.md](3d/references.md)                         | Source mã nguồn mở: cách tải, đổi vải, tối ưu model, màu, truy cập, GPU, license, texture          | 2026-12-04 |
| [threejs-learning-guide.md](3d/threejs-learning-guide.md) | Học Three.js và R3F từ đầu, nối tới scene trang chủ                                                | 2026-12-04 |
| [agent-skills.md](3d/agent-skills.md)                     | Skill hỗ trợ agent khi làm giao diện 3D                                                            | 2026-12-03 |

## Bộ vest 3D và Ảnh 360° (`suit-3d/`)

| File                                                     | Nội dung                                                                  | Ngày       |
| -------------------------------------------------------- | ------------------------------------------------------------------------- | ---------- |
| [README.md](suit-3d/README.md)                           | Kết luận, vai trò của khung 3D và Ảnh 360°, phạm vi thử đầu và các bước   | 2026-12-25 |
| [photo-360-capture.md](suit-3d/photo-360-capture.md)     | Chụp Bộ vest đen: số khung hình, thiết bị, ánh sáng, checklist, xử lý ảnh | 2026-12-25 |
| [photo-360-web.md](suit-3d/photo-360-web.md)             | Đưa Ảnh 360° lên trang chi tiết: dung lượng, cách tải, thao tác, lưu trữ  | 2026-12-25 |
| [real-suit-model.md](suit-3d/real-suit-model.md)         | So các cách có model 3D giống Bộ vest thật                                | 2026-12-25 |
| [trial-image-sources.md](suit-3d/trial-image-sources.md) | Hình tạm có giấy phép để thử trình xem Ảnh 360°                           | 2026-12-25 |

## Atelier và May đo (`atelier/`)

| File                                               | Nội dung                                                                                         | Ngày       |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------ | ---------- |
| [tailoring-domain.md](atelier/tailoring-domain.md) | Nghiệp vụ may Bộ vest: phương thức, Số đo, kiểu dáng, vải, chuẩn, dữ liệu cá nhân; phiếu đo nháp | 2026-12-04 |
| [website-survey.md](atelier/website-survey.md)     | Website bán vest, configurator và demo tham khảo, mức xác minh                                   | 2026-12-05 |
| [suit-styles.md](atelier/suit-styles.md)           | Kiểu vest phổ biến trên thế giới và ở Việt Nam: trường phái, hàng khuy, cổ trụ, tuxedo, dáng dài | 2026-12-05 |
| [page-design.md](atelier/page-design.md)           | Bố cục đề xuất các trang atelier và UX mobile còn mở                                             | 2026-12-05 |
