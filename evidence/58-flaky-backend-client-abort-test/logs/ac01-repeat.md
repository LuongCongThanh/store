# Repeat probe: backend-client "failures without a response"

Script `repeat58.mjs` (scratchpad, không commit), 2026-12-23, code cuối của branch: mỗi lượt `node node_modules/vitest/vitest.mjs run src/shared/api/backend-client.test.ts -t "failures without a response" --reporter=json`, kiểm đúng 1 file test, cộng lỗi và thời gian từng test.

- Runs: 200 separate `vitest run` processes (1000 test executions)
- Failed: 0
- Slowest test: 38 ms ("maps its own timeout to REQUEST_TIMEOUT and a caller abort to REQUEST_CANCELED", run 96)
- Wall time: 224 s
  Lượt đầu bị bỏ: script gọi qua shell nên `-t` bị tách và chạy gần cả bộ test, và có lúc code gốc được tráo vào để đối chứng; kết quả trên là lần chạy lại sạch.
