# AC01: JSON-LD trong HTML SSR thật

`next dev -p 3000` với `NEXT_PUBLIC_SITE_URL=http://127.0.0.1:3000`, `NEXT_PUBLIC_API_MOCKING=false`, 2026-12-23; đọc thẻ `application/ld+json` của HTML trả về (script tạm ở scratchpad, không commit). Dev server đã dừng sau khi kiểm.

| Trang             | HTTP | Số thẻ JSON-LD | `url`                      | `potentialAction.target`                                 |
| ----------------- | ---- | -------------- | -------------------------- | -------------------------------------------------------- |
| `/vi/search?q=ao` | 200  | 1              | `http://127.0.0.1:3000/vi` | `http://127.0.0.1:3000/vi/search?q={search_term_string}` |
| `/en/search?q=ao` | 200  | 1              | `http://127.0.0.1:3000/en` | `http://127.0.0.1:3000/en/search?q={search_term_string}` |

Trước khi sửa: `https://antigravity.store/{locale}/products?q={search_term_string}` (test `layout.test.tsx` đỏ 2/2).
