# Review Standards — 63 (mode main, lượt 1; base HEAD d73be5d)

Nguồn: `review-standards.diff`, CONTRIBUTING.md, docs/canonical/conventions/code-conventions.md, .claude/rules/process/testing.md, .claude/rules/core/typescript-strict-style.md. Mode main: cùng phiên với lúc viết code, chung ngữ cảnh.

- `gitTestEnv` có kiểu trả về rõ (`NodeJS.ProcessEnv`), không mutate input (`Object.fromEntries` trên bản lọc), không `any`/assertion. Nằm trong `testkit.ts`, file helper test đã có; header "Never spawns processes" vẫn đúng. Đạt.
- Import: `.claude/hooks/agent-guard.test.ts` import `../../scripts/agent-run/testkit`, cùng kiểu với `agent-guard.ts` import `../../scripts/agent-run/state`. `pnpm lint:tooling` xanh. Đạt.
- `checkout.test.ts`: `options.env ?? gitTestEnv()` giữ env do caller truyền; `prepareCheckout` không truyền env nên mọi lệnh đi qua helper. Đạt.
- Test: `// @vitest-environment node`, thư mục tạm dọn ở `afterEach`, không phụ thuộc thứ tự, tên test mô tả kết quả. Đạt.

Finding:

1. (fix) `scripts/agent-run/testkit.test.ts:34-40` (bản đầu): `userConfig` bắt mọi lỗi của `git config` và trả `''`, nên một lỗi git thật làm assertion "repo mồi không có `user.*`" xanh giả. Quy tắc: "Helpers must not contain sleeps, arbitrary retries, or a catch that swallows failure" (testing.md). Đã sửa: `spawnSync`, chỉ chấp nhận exit 0 hoặc 1.
