---
status: todo
blocked-by: [50-auth-session-real-api]
pr:
kind: logic
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 82: Đổi mật khẩu trong trang tài khoản

Branch: `feature/82-change-password`

Cross-repo blocked by: be-demo#100

Mỗi Ticket be-demo ở dòng trên phải nằm trong một Contract Version đã phát hành.

Work Item: `P2-IDN-SF-82` trong Phase 2 (workspace `docs/supporting/business-implementation/phases/phase-2.md`).

## Problem Statement

Khách hàng chưa đổi được mật khẩu khi đang đăng nhập (US-507). Backend thêm `PUT /api/v1/me/password { currentPassword, newPassword }`: đổi xong thì giữ Phiên đăng nhập đang dùng, trả access token mới và refresh cookie mới, và đăng xuất mọi thiết bị khác (BR-AUTH-06). `GET /me` trả `hasPassword`; Tài khoản chỉ đăng nhập bằng Google chưa có mật khẩu.

## Solution

Thêm mục "Đổi mật khẩu" vào trang tài khoản (`(shop)/(protected)/account`). Hàm gọi API trong `account/_lib/api/`.

## Acceptance criteria

- [ ] Form: mật khẩu hiện tại, mật khẩu mới, nhập lại mật khẩu mới; kiểm ở client theo BR-AUTH-03 và hiện từng điều kiện còn thiếu (US-507 AC1).
- [ ] Sai mật khẩu hiện tại (`400`): báo dưới ô mật khẩu hiện tại, không đổi gì.
- [ ] Thành công: dùng access token mới Backend trả, vẫn đăng nhập, báo "Đã đổi mật khẩu. Các thiết bị khác đã bị đăng xuất" (US-507 AC2).
- [ ] `hasPassword = false`: không hiện form; hiện "Tài khoản của bạn đăng nhập bằng Google. Đặt mật khẩu qua Quên mật khẩu" kèm link tới trang quên mật khẩu (US-507 AC3).
- [ ] Chuỗi hiển thị có đủ vi và en.

## Kiểm tra

- `pnpm typecheck`, `pnpm test`.
- Playwright project `real-backend`: đăng nhập ở hai context → đổi mật khẩu ở context 1 → context 1 vẫn dùng được, context 2 về Khách vãng lai sau lần gọi API kế tiếp.
- Kiểm trên trình duyệt: vi + en, sáng + tối, mobile và desktop.
