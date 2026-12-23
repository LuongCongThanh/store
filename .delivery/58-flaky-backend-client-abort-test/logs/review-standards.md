# Review Standards — 58 (mode main, lượt 1; base HEAD d73be5d)

Nguồn: `review-standards.diff`, CONTRIBUTING.md, docs/canonical/conventions/code-conventions.md, .claude/rules/core/typescript-strict-style.md, .claude/rules/data/error-handling.md, .claude/rules/process/testing.md. Mode main: cùng phiên với lúc viết code, chung ngữ cảnh.

- `rejectOnAbort` là helper private của `backend-client.ts`, kiểu trả về rõ, không `any`/assertion; lý do huỷ (`unknown`) được thu hẹp bằng `instanceof Error` trước khi reject (`prefer-promise-reject-errors`). Listener gỡ ở `finally` của `send`, không rò listener khi request xong trước khi huỷ. Đạt.
- Không có floating promise: cả hai `Promise.race` đều được `await`; `Promise.race` đăng ký handler cho fetch thua cuộc nên lỗi muộn của nó không thành unhandled rejection. Đạt.
- Error flow giữ nguyên: mọi lỗi không có response vẫn qua `noResponseError` sau `options.rethrow`; không thêm lớp lỗi mới (error-handling.md). Đạt.
- Shared code (`src/shared/`): hành vi cũ là mặc định, chỉ thêm đường kết thúc khi signal huỷ; consumer `browser-client.ts`, `server-backend-client.ts`, `catalog.api.ts`, `catalog.ts` chạy trong `pnpm test`. Đạt.
- Test: MSW `onUnhandledRequest: 'error'` giữ nguyên; handler `stalledSizes` không treo vô hạn; `vi.fn<typeof fetch>` chỉ thay `fetch` qua option có sẵn của client; tên test mô tả kết quả; không sleep, không tăng timeout. Đạt.

Finding:

1. (nit) `src/shared/api/backend-client.ts:45` (bản đầu): JSDoc của `rejectOnAbort` nói reject "with the signal's reason", nhưng lý do không phải `Error` được gói thành `AbortError`. Đã sửa JSDoc.
