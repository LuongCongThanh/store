# Review: Spec

Không có lỗi chặn, không thiếu requirement nào trong code.

1. medium, `Header.tsx` `CountBadge`: badge `99+` đổi ở mọi viewport, trái "Từ 390 px đến dưới 640 px giữ nguyên giao diện" và "Từ 1024 px trở lên giữ nguyên giao diện".
2. low, TC-HEADER-003: chưa đo nút tài khoản khi đã đăng nhập.
3. low, TC-HEADER-004: chỉ so trái và phải, chưa so trên và dưới.
4. low, TC-HEADER-001 và TC-HEADER-002: "nằm trọn trong màn hình" chưa xét chiều dọc.

Q5, Q6, Q7 phù hợp với ticket. Q9 ticket không yêu cầu, chỉ tăng vùng bấm của logo. Reviewer tính lại SHA-256 của 16 cặp ảnh và thấy khớp.
