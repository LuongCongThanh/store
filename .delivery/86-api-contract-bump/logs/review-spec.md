# Review Spec — ticket 86 (worker riêng, base `b15244f`, `review-spec.diff` + `review-test-titles.txt`)

| AC   | Assertion                                                                                   | Đủ?                                       |
| ---- | ------------------------------------------------------------------------------------------- | ----------------------------------------- |
| AC01 | `scripts/gen-api.mjs:9` pin; `gen:api` không diff (report); CI `openapi-contract` khi có PR | Có, ở mức trước PR                        |
| AC02 | gate typecheck GREEN; `satisfies` trong `endpoints.ts`                                      | Có                                        |
| AC03 | `catalog.mapper.test.ts:75-78` `toEqual` giữ `colorId: null`                                | Có                                        |
| AC04 | `useVariantSelection.test.ts:73,80,90,100`; `e2e/pdp.spec.ts:50,54-56`                      | Có, đủ nhánh Q3                           |
| AC05 | `evidence/86-api-contract-bump/ssr-be-demo.md`: 4 trang 200, HTML có tên, `lang` đúng       | Có, kèm giới hạn (v0.22.2, ảnh không url) |
| AC06 | gate verify GREEN                                                                           | Thiếu `format:check`                      |

- P1 (missing) AC06: gate không chạy `pnpm format:check`; CI job "Lint & format" chạy lệnh này. Đề xuất: chạy và ghi kết quả.
- P2 (possibly wrong) `evidence/…/INDEX.md`: TC-IMG-001..005 ghi Kind `e2e` dù là Vitest. Report only.
- P3 (possibly wrong) AC05 chạy trên be-demo v0.22.2 (Q6). Report only; PR body nói rõ.
- P4 (out of scope) `backend-client.test.ts:154-157,178,186` ngoài `allow-test-changes`; chỉ đổi request, Q2 đã phủ. Report only.

Phạm vi: không ánh xạ trường May đo; không đụng auth/giỏ/checkout ngoài test transport. Không finding chặn PR.
