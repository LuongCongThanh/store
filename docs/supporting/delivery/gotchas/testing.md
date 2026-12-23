# Gotchas: Vitest và test tooling

- **Vòng lặp chạy lại một test bằng `-t "…"` chạy gần cả bộ test** — cause: Vitest 4 không có `--repeat`, và script gọi qua `shell: true` trên Windows tách chuỗi `-t`. Fix: gọi thẳng `node node_modules/vitest/vitest.mjs` không qua shell và kiểm số file mỗi lượt. (58-flaky-backend-client-abort-test)
- **Test treo hiếm gặp, không tái hiện được** — cause: hành vi phụ thuộc thời điểm GC chạy. Fix: probe với `NODE_OPTIONS=--expose-gc` và gọi `gc()` để lỗi hiếm thành lỗi chắc chắn trước khi sửa. (58-flaky-backend-client-abort-test)
