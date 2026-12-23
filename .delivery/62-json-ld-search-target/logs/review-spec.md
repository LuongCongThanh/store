# Review Spec — 62 (mode main, lượt 1; base HEAD d73be5d)

Nguồn: spec, plan, `review-spec.diff`, `review-test-titles.txt`, `check-ac-trace` OK.

| AC   | Assertion                                                              | Kết quả mong đợi                                                              | Quan sát thế nào                                |
| ---- | ---------------------------------------------------------------------- | ----------------------------------------------------------------------------- | ----------------------------------------------- |
| AC01 | `layout.test.tsx:23-30` (`vi`, `en`); `evidence/…/logs/ssr-json-ld.md` | `target` = `${origin}/${locale}/search?q={search_term_string}`, origin từ env | `toMatchObject` trên JSON-LD đã parse; SSR thật |
| AC01 | `env.test.ts` khối `readSiteOrigin`                                    | bỏ `/` cuối; biến rỗng → `http://localhost:3000`                              | `toBe`                                          |
| AC02 | `layout.test.tsx:15`, `:28`                                            | đúng một thẻ `application/ld+json`, có `target`                               | `querySelectorAll` trên HTML render             |
| AC03 | `e2e/search.spec.ts:16-27`; `SearchClient.test.tsx`                    | `/vi/search?q=` liệt kê sản phẩm khớp; từ khoá không khớp → trạng thái rỗng   | Playwright Chromium trên harness catalog        |
| AC04 | gate verify; `pnpm format:check`                                       | xanh                                                                          | summary gate                                    |

Không có finding. Ghi chú: `e2e/search.spec.ts` chập chờn khi 4 worker (có cả trên `dev`), bằng chứng AC03 lấy từ lượt `--workers=1` và gate verify; ghi ở report mục 5.
