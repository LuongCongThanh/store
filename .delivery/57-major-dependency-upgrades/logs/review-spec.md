# Spec

Cách chạy: lượt riêng sau Standards, đọc `review-spec.diff` và assertion của từng test. Người review cũng là người viết code.

- AC01: 35 dòng `uses:` ở đúng major. P1 (thiếu, ghi lại): `upload-artifact@v7` chưa chạy vì job tắt; người dùng chuyển phần này sang ticket 87 (Q2).
- AC02: TC-DEP-002 so số test xanh và đỏ của từng file và bốn chỉ số coverage của từng file, không chỉ so tổng.
- AC03: mỗi TC-FORM đọc câu lỗi người dùng thấy ở từng field và kiểm không có hành động gửi đi; cả tám đỏ khi bỏ `zodResolver`.
- AC04: `.github/dependabot.yml` không đổi so với `dev`.
- P2 (ngoài phạm vi, ghi lại): `delivery.config.json` thêm `testExclude`; theo Q3 và Q9.
