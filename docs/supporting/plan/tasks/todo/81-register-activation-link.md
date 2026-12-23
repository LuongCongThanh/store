---
status: todo
blocked-by: [50-auth-session-real-api]
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Đăng ký bằng Link kích hoạt và một trang đặt mật khẩu

Cross-repo blocked by: — (be-demo#96 đã `done`; pin Contract Version từ `openapi-v0.12.0` trở lên, Storefront đang pin `openapi-v0.9.0`)

## Yêu cầu

**Vấn đề.** Form đăng ký hiện hỏi mật khẩu và trả phiên ngay (`RegisterForm.tsx`, `AuthSessionResponse`); đặt lại mật khẩu ở route `reset-password/[token]`. Backend đổi theo ADR 0022 của be-demo: đăng ký chỉ gồm email, họ tên và đồng ý dữ liệu; Backend gửi **Link kích hoạt** `{FRONTEND_URL}/set-password?token=…`; mọi link email (kích hoạt và đặt lại) dùng chung `POST /api/v1/auth/set-password { token, password }`; phản hồi đăng ký, gửi lại và quên mật khẩu không bao giờ cho biết email đã có Tài khoản hay chưa (BR-AUTH-01). Nghiệp vụ: US-501, US-503 và luồng ở be-demo `docs/canonical/business/07-identity-access.md` §3.1, §3.5.

**Giải pháp.** Viết lại màn hình đăng ký, thêm màn "Kiểm tra email", một route `set-password` dùng chung cho kích hoạt và đặt lại, và nối quên mật khẩu với API thật. Hàm gọi API trong `(auth)/_lib/api/auth.ts`, theo cách 50 đã dựng.

**Tiêu chí hoàn tất.**

- [ ] Form đăng ký chỉ gồm email, họ tên và checkbox đồng ý xử lý dữ liệu cá nhân, không tick sẵn, có link chính sách bảo mật; không có ô mật khẩu, không có ô số điện thoại; chưa tick thì không gửi được (US-501 AC1, CMP-01). Gửi kèm `locale` đang dùng (BR-AUTH-10).
- [ ] Gửi đăng ký hợp lệ luôn chuyển sang màn "Kiểm tra email để kích hoạt tài khoản", có nút "Gửi lại email" gọi `POST /api/v1/auth/resend-activation` (US-501 AC3).
- [ ] Route `[locale]/(auth)/set-password` đọc `token` từ query. Link Backend không có locale (`/set-password?token=…`); proxy chuyển hướng sang trang có locale mà vẫn giữ `token` (có test cho `src/proxy.ts`).
- [ ] Trang đặt mật khẩu: mật khẩu và nhập lại, kiểm ở client theo BR-AUTH-03 (ít nhất 15 ký tự, có chữ hoa, chữ thường, chữ số, ký tự đặc biệt), hiện từng điều kiện còn thiếu. Thành công thì Backend cấp phiên; Storefront lưu session như đăng nhập (50) và về trang chủ đã đăng nhập (US-501 AC4).
- [ ] Link không còn hiệu lực (`400`) hoặc thiếu `token`: một màn duy nhất "Link không còn hiệu lực" kèm ô email và nút "Gửi link mới" gọi `POST /api/v1/auth/forgot-password`. Backend trả cùng một mã lỗi cho link kích hoạt và link đặt lại, nên Storefront không tách hai nhánh; `forgot-password` gửi Link kích hoạt mới cho Khách hàng Chờ kích hoạt và link đặt lại cho Tài khoản Hoạt động (US-501 AC5, US-503 AC2).
- [ ] Quên mật khẩu gọi `POST /api/v1/auth/forgot-password`, luôn hiện "Nếu email tồn tại, chúng tôi đã gửi hướng dẫn" (US-503 AC1).
- [ ] Xoá route `reset-password/[token]`, `ResetPasswordForm` và caller của `verify-email`, `resend-verification`, `reset-password`; xoá handler MSW tương ứng khi không còn test dùng.
- [ ] `token` không vào log, analytics, Web Storage; xoá khỏi thanh địa chỉ sau khi đọc.
- [ ] Chuỗi hiển thị có đủ vi và en.

**Kiểm tra.**

- `pnpm typecheck`, `pnpm test`, `pnpm build && pnpm check:no-msw`.
- Playwright project `real-backend` với Backend local: đăng ký → mở Link kích hoạt trong Mailpit → đặt mật khẩu → đang đăng nhập; mở lại cùng link thì thấy "Link không còn hiệu lực"; quên mật khẩu → link đặt lại → đăng nhập bằng mật khẩu mới.
- Kiểm trên trình duyệt: vi + en, sáng + tối, mobile và desktop.
