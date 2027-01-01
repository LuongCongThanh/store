# Review Standards

2 vi phạm cứng, 5 smell. Chỉ đọc diff và source, không chạy test. Code UI, i18n và token: không có vi phạm cứng.

- S1 (cứng) `OrderDetailClient.test.tsx:57,70,82,90`, `OrderStatusBadge.test.tsx`, `e2e/orders.spec.ts:12`: test không nhắc `SF-RET-01` (`docs/canonical/testing/strategy.md`, Quy ước).
- S2 (cứng) `docs/canonical/testing/traceability.md:32`: dòng ghi tầng `C`, thiếu `E`.
- S3 (smell) `OrderDetailClient.test.tsx:87`: `queryByText(/quá hạn/)` luôn đạt. Nên assert câu chính sách với đơn 1001.
- S4 (smell) `e2e/orders.spec.ts:11-29`: lặp chi tiết của TC-RET-001 và TC-RET-004 (`process/testing.md`).
- S5 (smell) `order-fixtures.ts:172-175`: đơn `DELIVERED` có `delivered_at: null`.
- S6 (smell) `order-transitions.ts:19-39`: `canAdminTransition`, `adminTransitionsFrom` không còn consumer, có từ trước.
- S7 (smell) `OrderDetailClient.tsx:98`, `order-transitions.ts:14`, `order-fixtures.ts:159`: ba comment lặp điều kiện của `canCancelOrder`.
