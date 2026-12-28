# 57-major-dependency-upgrades: Nâng các dependency major — Spec

|                 |                                                                                                               |
| --------------- | ------------------------------------------------------------------------------------------------------------- |
| Ticket          | [57-major-dependency-upgrades](../../../docs/supporting/plan/tasks/done/57-major-dependency-upgrades/spec.md) |
| Linked docs     | Release notes của bốn action, `@hookform/resolvers` 6 và 7; migration guide Vitest 5                          |
| API contract    | —                                                                                                             |
| External status | Mọi phiên bản đích đã phát hành                                                                               |

## 1. What the ticket does

Nâng ba nhóm dependency major do Dependabot để lại: bốn GitHub Action, Vitest 5 và `@hookform/resolvers` 7. Không đổi hành vi storefront. Người dùng chốt một PR, mỗi nhóm một commit.

## 2. AC table

| AC   | Short text (bound to the source wording)                                                            | Owner | Other service does | This project does            | Screen / area | Mockup |
| ---- | --------------------------------------------------------------------------------------------------- | ----- | ------------------ | ---------------------------- | ------------- | ------ |
| AC01 | Workflow dùng `checkout@v7`, `setup-node@v7`, `pnpm/action-setup@v6`, `upload-artifact@v7`; CI xanh | local | GitHub chạy CI     | Đổi `uses:` ở ba workflow    | CI            | —      |
| AC02 | `vitest` và `@vitest/*` ở major 5; `pnpm test` và coverage cho cùng kết quả như trước               | local | —                  | Nâng hai gói, sửa setup      | Test          | —      |
| AC03 | `@hookform/resolvers` ở major 7; validation của mọi form hiển thị lỗi như trước                     | local | —                  | Nâng gói, thêm test bảy form | Bảy form      | —      |
| AC04 | Không bật lại PR major tự động trong `.github/dependabot.yml`                                       | local | —                  | Giữ nguyên file              | CI            | —      |

To code: AC01, AC02, AC03. AC04 chỉ kiểm.

## 3. API

| API | New / changed | Request / response change | AC  |
| --- | ------------- | ------------------------- | --- |
| —   | —             | Không đổi                 | —   |

New errors to handle: không.

## 4. Screens / modules

Bảy form dùng `zodResolver`: đăng ký, quên mật khẩu, đăng nhập, đặt lại mật khẩu, địa chỉ, hồ sơ, checkout. Mã form không đổi.

## 5. Questions and decisions

| #   | AC   | What is unclear                                              | Options                          | Recommendation (bound to the AC)                                | Decision                                                                | Source (doc / user, date / default: rule)  | Long-lived? |
| --- | ---- | ------------------------------------------------------------ | -------------------------------- | --------------------------------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------ | ----------- |
| Q1  | AC01 | Ba PR hay một PR                                             | ba PR / một PR                   | Một PR, mỗi nhóm một commit                                     | Một PR, mỗi nhóm một commit                                             | user, 2026-12-28                           | no          |
| Q2  | AC01 | Artifact không kiểm được khi job tắt                         | v7 và giữ tắt / bật job / giữ v4 | v7, giữ tắt, kiểm ở ticket 87                                   | v7, giữ tắt, kiểm ở ticket 87                                           | user, 2026-12-28                           | no          |
| Q3  | AC02 | `checkout.test.ts` đỏ trên máy chạy tự động, cả khi chưa sửa | chấp nhận / chờ                  | Chấp nhận riêng test này                                        | Chấp nhận riêng test này, CI là chuẩn                                   | user, 2026-12-28                           | no          |
| Q4  | AC02 | Kiểu matcher jest-dom lỗi với Vitest 5                       | đổi import / nâng jest-dom       | Đổi import setup, giữ jest-dom 6.10.0                           | Đổi import setup                                                        | default: thay đổi nhỏ nhất                 | no          |
| Q5  | AC02 | `@vitest/eslint-plugin` không có major 5                     | giữ / nâng                       | Giữ 1.6.28                                                      | Giữ 1.6.28                                                              | npm: latest 1.6.29, đánh số riêng          | no          |
| Q6  | AC03 | Chưa form nào có test lỗi validation                         | thêm test / kiểm tay             | Thêm một test mỗi form, chạy trên bản 5 trước                   | Thêm test                                                               | default: AC cần bằng chứng                 | no          |
| Q7  | —    | Delivery target                                              | review / commit / push / pr      | pr                                                              | pr                                                                      | AGENTS.md: task ready-for-agent được mở PR | no          |
| Q8  | AC02 | Skill `vitest` còn ghi Vitest 4.x                            | sửa ngay / để sau                | Để sau: sửa thì gate bắt buộc `test:tooling`, đỏ ở máy này (Q3) | Để sau, ghi vào report                                                  | default: ngoài AC                          | no          |
| Q9  | AC02 | Gate không loại được test đã chấp nhận ở Q3                  | thêm `testExclude` / để gate đỏ  | Thêm đúng giá trị `onboard --scan` đề xuất                      | Thêm vào `delivery.config.json`; chỉ loại test trong `acceptedRedTests` | Q3; cơ chế sẵn có của dt                   | no          |

New glossary terms: none.

## 7. Source change history

| Date       | Source (old → new version)          | AC   | Kind (added / changed / removed / wording) | Change (quote)                      | Impact (slice, file, test) | Found in phase |
| ---------- | ----------------------------------- | ---- | ------------------------------------------ | ----------------------------------- | -------------------------- | -------------- |
| 2026-12-28 | ticket 01bdf300963b → bản ghi Q1–Q3 | AC01 | changed                                    | Kiểm artifact chuyển sang ticket 87 | Chưa có code               | spec           |
