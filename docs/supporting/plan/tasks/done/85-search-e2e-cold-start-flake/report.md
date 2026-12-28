# Report 85

- **PR:** #291
- **Ngày merge:** 2026-12-28

## Đã làm

- `e2e/support/warm-routes.ts`: bước `globalSetup` của Playwright, mở `/vi/home`, `/vi/products` và `/vi/search` lần lượt trước test đầu tiên. Route nào không mở được thì dừng cả lượt và nêu tên route.
- `playwright.config.ts`: khai báo bước đó. Config production và real-backend không đổi.
- Gotcha E2E: ghi lại nguyên nhân đúng và cách xử lý, thay cho lời khuyên "chạy lại khi cache đã ấm".

## Nguyên nhân gốc

| Triệu chứng                                   | Nguyên nhân                                                                                                                                                                                                                              |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| URL vẫn là `/vi/home` sau khi nhấn Enter      | `/vi/search` biên dịch lần đầu lâu hơn 5 s mà `toHaveURL` chờ (lượt đỏ: 5,7 s và 5,3 s; lượt xanh: 2,4 s và 2,5 s). Log dev server có `GET /vi/search?q=Running+Shoe`, nên phím Enter đã được nhận.                                      |
| `Unexpected end of JSON input`, trang trả 500 | `next dev` (16.4.6, `next-dev-server.js` dòng 601–638) đọc rồi ghi đè `prerender-manifest.json` sau khi biên dịch mỗi route, không khóa. Hai route biên dịch cùng lúc thì một bên đọc phải file đang rỗng. Lỗi ở Next, không ở code app. |

Mở 13 route song song trên dev server nguội: 2/2 lượt có một lần đọc file rỗng và một trang 500. Mở lần lượt: 0/2. Số đo đầy đủ: `.delivery/85-search-e2e-cold-start-flake/logs/root-cause.md`.

## Lệch so với spec và rủi ro còn lại

- Ticket đoán header chưa hydrate và đề nghị spec chờ một tín hiệu. Bằng chứng ở trên cho thấy nguyên nhân khác, nên `e2e/search.spec.ts` không đổi.
- `playwright.config.ts` nằm ngoài `e2e/`; chỉ thêm một dòng `globalSetup`.
- Lỗi JSON không tự xuất hiện trong lượt nào của `search.spec.ts` trước khi sửa. Bằng chứng cho nó là phép thử mở route song song.
- `catalog`, `pdp` và `home` mở những route chưa có trong danh sách, nên với 4 worker vẫn có thể đỏ khi nguội. Trước khi sửa, bốn spec chạy chung đỏ 2–6 test mỗi lượt trong 4 lượt. Chưa đo lại sau khi sửa.
- Mỗi lượt chạy bằng `playwright.config.ts` phải biên dịch ba route trước, kể cả khi spec không dùng tới chúng.

## Test cũ đã chạm

Không có.

## Kiểm tra

- Ngay sau `pnpm build` (env của CI): `e2e/search.spec.ts` với `--workers=1` xanh 5/5 lượt; với số worker mặc định (4) xanh 5/5 lượt, log dev server không có lỗi JSON. Không retry; `.next/dev` bị xóa trước mỗi lượt để dev server nguội.
- Cùng điều kiện, bỏ bản sửa: 1 worker đỏ 1/3 lượt.
- `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm format:check`, `pnpm docs:check`, `pnpm lint:tooling`, `pnpm test:tooling` xanh.
- Job E2E của CI (`production-browser`) đang tắt theo ticket 87 và cũng không chạy spec này, nên CI không kiểm lại phần E2E.

Bằng chứng: `evidence/85-search-e2e-cold-start-flake/INDEX.md`.
