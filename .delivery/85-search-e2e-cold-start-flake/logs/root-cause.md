# Nguyên nhân gốc: `e2e/search.spec.ts` đỏ khi dev server nguội

Đo ngày 2026-12-28, Next 16.4.6, commit `dd05a85`, `.next` bị xóa trước mỗi lượt.

## Triệu chứng 1: URL vẫn là `/vi/home`

`pnpm exec playwright test e2e/search.spec.ts --project=chromium --workers=1`: test đầu tiên đỏ ở `toHaveURL` (5 s). Log dev server của lượt đó:

```text
GET /vi/home 200 in 5.8s
GET /vi/search?q=Running+Shoe 200 in 5.7s (next.js: 4.5s)
```

Request tới `/vi/search` có mặt, nên phím Enter đã được nhận. Route biên dịch lần đầu lâu hơn thời gian `toHaveURL` chờ.

## Triệu chứng 2: `Unexpected end of JSON input`

`next/dist/server/dev/next-dev-server.js` dòng 601–638: khi một route có `generateStaticParams` vừa biên dịch xong, dev server đọc `prerender-manifest.json`, thêm route rồi `writeFile` đè lên. Không có khóa, và `writeFile` làm rỗng file trước khi ghi.

Mở 13 route trên dev server nguội, `readFile`/`writeFile` được ghi log bằng một file nạp qua `NODE_OPTIONS=--require`:

| Cách mở   | Lượt | Lần đọc file rỗng | Lỗi JSON | Trang trả 500 |
| --------- | ---- | ----------------- | -------- | ------------- |
| Song song | 1    | 1                 | 1        | 1             |
| Song song | 2    | 1                 | 1        | 1             |
| Lần lượt  | 1    | 0                 | 0        | 0             |
| Lần lượt  | 2    | 0                 | 0        | 0             |

Lượt song song 1, thời gian tính bằng mili giây từ lúc bắt đầu ghi:

```text
0    write-start
23   EMPTY-READ  next-dev-server.js:601
101  write-end
SyntaxError: Unexpected end of JSON input   page: '/vi/cart'
GET /vi/cart 500 in 8.3s
```

## Trước và sau khi sửa

`e2e/search.spec.ts`, Chromium, không retry; `.next/dev` bị xóa trước mỗi lượt. Dòng "sau build" chạy ngay sau `pnpm build` với env của CI.

| Cấu hình            | Worker       | Xanh | Lỗi JSON | Lần đầu biên dịch `/vi/search`                    |
| ------------------- | ------------ | ---- | -------- | ------------------------------------------------- |
| Trước, `.next` rỗng | 1            | 0/1  | 0        | 5,7 s, trong lúc test chờ                         |
| Trước, sau build    | 1            | 2/3  | 0        | 2,4 s, 5,3 s (lượt đỏ), 2,5 s, trong lúc test chờ |
| Trước, `.next` rỗng | 4            | 1/1  | 0        | 3,9 s, trong lúc test chờ                         |
| Sau, sau build      | 1            | 5/5  | 0        | 1,2–2,4 s, trước test đầu tiên                    |
| Sau, sau build      | 4 (mặc định) | 5/5  | 0        | 1,3–3,0 s, trước test đầu tiên                    |

Lỗi JSON không tự xuất hiện trong lượt nào của spec này trước khi sửa; nó chỉ được tái hiện bằng cách mở 13 route song song ở trên.
