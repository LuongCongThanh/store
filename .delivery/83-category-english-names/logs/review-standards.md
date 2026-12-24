# Review Standards — 83-category-english-names

Mode: parallel (agent mới, không chung ngữ cảnh với lúc viết code). Input: `logs/review-standards.diff`, base HEAD.

Không có finding high/medium. Transform pure có unit test (`localizeCategoryData`), hook gắn qua `select`; `useCallback` đúng lý do (identity ổn định cho `select`); key i18n `vi`/`en` khớp; MSW `onUnhandledRequest: 'error'`; query bằng `getByRole`.

| #   | Severity | File:line                             | Finding                                                                 | Standard                                                                   | Đề xuất                         |
| --- | -------- | ------------------------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------- | ------------------------------- |
| S1  | low      | `src/lang/{en,vi}/product.json:25-31` | `genderOptions` đổi từ một dòng sang nhiều dòng, không đổi nội dung     | git-workflow.md: "Do not mix repo-wide formatting … into a feature commit" | revert khối đó                  |
| S2  | low      | `useCategoryTree.test.tsx`            | Wrapper riêng thay `renderWithProviders` (helper cố định `locale="vi"`) | testing.md: "reuse a helper like `renderWithProviders`…"                   | report only, thêm comment lý do |
| S3  | smell    | `e2e/catalog.spec.ts` TC-CAT-010      | Kiểm lại tên đã có ở unit/component test                                | testing.md: "Do not test the same detail at every layer"                   | report only                     |
| S4  | smell    | `catalogQuery.ts:34`                  | `locale: string` so với `'en'`; repo có union `Locale`                  | typescript-strict-style.md: dùng string literal union                      | report only                     |

Ghi chú: `CategoryPageClient.test.tsx` không test loading/error (do `QueryState` dùng chung, ngoài phạm vi). SF-I18N-01 trong `traceability.md` còn `Not assessed`.
