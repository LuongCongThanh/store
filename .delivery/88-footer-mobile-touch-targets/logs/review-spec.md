# Review: Spec

Không có lỗi chặn. Code đáp ứng mục Solution và không vượt phạm vi.

1. possibly wrong, `report.md`: dẫn gate `verify` và INDEX khi hai file chưa có (gate đang chạy lúc review).
2. missing, `e2e/home.spec.ts:77`: không có assertion cho "chữ căn giữa theo chiều dọc, mép trái của chữ giữ nguyên".
3. missing, AC03: script so ảnh nằm ngoài repo nên assertion chưa được đọc; bốn cặp PNG có SHA-256 trùng nhau.

AC01 `:84`, AC02 `:100` và `:103`, AC04 `:116-119`, AC05 test không đổi, AC06 dòng 88 của chỉ mục: đạt. AC07: không đánh giá vì gate chưa xong.
