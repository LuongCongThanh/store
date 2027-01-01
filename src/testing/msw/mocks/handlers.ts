import { ENDPOINTS } from '@/shared/api/endpoints';
import { http, HttpResponse } from 'msw';

import { createAddress, deleteAddress, getAddresses, setDefaultAddress, updateAddress } from '@/testing/msw/mocks/address-fixtures';
import {
  consumeResetToken,
  createResetToken,
  createSession,
  createUser,
  findUserByAccessToken,
  findUserByEmail,
  revokeAllSessionsForUser,
  revokeByRefreshToken,
  rotateRefreshToken,
  setUserPassword,
  toPublicUser,
  updateUserProfile,
} from '@/testing/msw/mocks/auth-fixtures';
import { mergeAccountCart, resolveSkus } from '@/testing/msw/mocks/cart-fixtures';
import { findProductBySkuId } from '@/testing/msw/mocks/catalog-fixtures';
import {
  addAccountOrder,
  allocateOrderId,
  cancelOrderForCustomer,
  getAccountOrder,
  getAccountOrders,
  getOrderByRequestKey,
  recordRequestKey,
} from '@/testing/msw/mocks/order-fixtures';
import { consumeReservation, createReservation } from '@/testing/msw/mocks/reservation-fixtures';
import { mergeAccountWishlist, resolveProducts } from '@/testing/msw/mocks/wishlist-fixtures';

const SHIPPING_FEE_BY_METHOD = { standard: 30_000, express: 60_000 } as const;

function errorResponse(status: number, code: string, message: string) {
  return HttpResponse.json({ error: { code, message } }, { status });
}

/** MSW request handlers shared by both the browser worker and the node server — see ./`../testing`. */
export const handlers = [
  // Public catalog reads (`/api/v1/products`, `/categories`, `/sizes`, `/colors`) go to the real API
  // through the Next.js rewrite; no mock handlers for them (slice B1).

  http.post(`*${ENDPOINTS.auth.register}`, async ({ request }) => {
    const body = (await request.json()) as { email: string; password: string; firstName: string; lastName: string };

    if (findUserByEmail(body.email) !== undefined) {
      return errorResponse(409, 'EMAIL_TAKEN', 'Email đã được sử dụng.');
    }

    const user = createUser(body);
    const { access, refresh } = createSession(user.id);
    return HttpResponse.json({ user: toPublicUser(user), access, refresh }, { status: 201 });
  }),

  http.post(`*${ENDPOINTS.auth.login}`, async ({ request }) => {
    const body = (await request.json()) as { email: string; password: string };
    const user = findUserByEmail(body.email);

    if (user?.password !== body.password) {
      return errorResponse(401, 'INVALID_CREDENTIALS', 'Email hoặc mật khẩu không đúng.');
    }

    const { access, refresh } = createSession(user.id);
    return HttpResponse.json({ user: toPublicUser(user), access, refresh });
  }),

  http.post(`*${ENDPOINTS.auth.refresh}`, async ({ request }) => {
    const body = (await request.json()) as { refreshToken: string };
    const result = rotateRefreshToken(body.refreshToken);

    if (result.status !== 'ok') {
      return errorResponse(401, 'REFRESH_INVALID', 'Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại.');
    }

    return HttpResponse.json({ access: result.access, refresh: result.refresh });
  }),

  http.post(`*${ENDPOINTS.auth.logout}`, async ({ request }) => {
    const body = (await request.json().catch(() => null)) as { refreshToken?: string } | null;
    if (body?.refreshToken !== undefined) revokeByRefreshToken(body.refreshToken);
    return HttpResponse.json({});
  }),

  // Always 200 regardless of whether the email exists — no account-enumeration signal. `devResetToken`/
  // `devUid` are a mock-only convenience so tests can complete the flow without a real email transport;
  // a real backend would email the link, never return the token in the response body.
  http.post(`*${ENDPOINTS.auth.forgotPassword}`, async ({ request }) => {
    const body = (await request.json()) as { email: string };
    const user = findUserByEmail(body.email);

    if (user === undefined) {
      return HttpResponse.json({ message: 'Nếu email tồn tại, link đặt lại mật khẩu đã được gửi.' });
    }

    const { token, uid } = createResetToken(user.id);
    return HttpResponse.json({ message: 'Nếu email tồn tại, link đặt lại mật khẩu đã được gửi.', devResetToken: token, devUid: uid });
  }),

  http.post(`*${ENDPOINTS.auth.resetPassword}`, async ({ request }) => {
    const body = (await request.json()) as { token: string; uid: string; new_password1: string; new_password2: string };

    if (body.new_password1 !== body.new_password2) {
      return errorResponse(400, 'PASSWORD_MISMATCH', 'Mật khẩu xác nhận không khớp.');
    }

    const user = consumeResetToken(body.token, body.uid);
    if (user === undefined) {
      return errorResponse(400, 'RESET_TOKEN_INVALID', 'Link đặt lại mật khẩu không hợp lệ hoặc đã hết hạn.');
    }

    setUserPassword(user, body.new_password1);
    revokeAllSessionsForUser(user.id);
    return HttpResponse.json({});
  }),

  http.get(`*${ENDPOINTS.profile.me}`, ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));

    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    return HttpResponse.json(toPublicUser(user));
  }),

  // Profile update (issue #15) — email/id/role aren't editable this way.
  http.patch(`*${ENDPOINTS.profile.update}`, async ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as { firstName?: string; lastName?: string; phone?: string };
    return HttpResponse.json(toPublicUser(updateUserProfile(user, body)));
  }),

  // CartItem is {skuId, quantity} only (glossary.md) — price/stock are never cached client-side, so the
  // Cart hook re-resolves against the live SKU through this endpoint every time it needs to display or
  // total the cart. Unknown ids are silently dropped (SKU no longer exists).
  http.get(`*${ENDPOINTS.cart.skus}`, ({ request }) => {
    const idsParam = new URL(request.url).searchParams.get('ids') ?? '';
    const skuIds = idsParam.split(',').filter((id) => id !== '');
    return HttpResponse.json({ data: resolveSkus(skuIds) });
  }),

  // Merge-after-login (Decision #36): sums quantity per matching SKU with whatever the account already
  // had, clamps each line to current stock, and returns the merged cart resolved against live SKU data.
  http.post(`*${ENDPOINTS.cart.merge}`, async ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as { items: Array<{ skuId: string; quantity: number }> };
    const merged = mergeAccountCart(user.id, body.items);
    return HttpResponse.json({
      data: resolveSkus(merged.map((i) => i.skuId)).map((sku) => ({ ...sku, quantity: merged.find((m) => m.skuId === sku.skuId)?.quantity ?? 0 })),
    });
  }),

  // Wishlist references Product only, no SKU/quantity (glossary.md) — resolves live Product data for
  // display, same never-cache-on-the-client pattern as Cart's `/api/catalog/skus`.
  http.get(`*${ENDPOINTS.wishlist.products}`, ({ request }) => {
    const idsParam = new URL(request.url).searchParams.get('ids') ?? '';
    const productIds = idsParam.split(',').filter((id) => id !== '');
    return HttpResponse.json({ data: resolveProducts(productIds) });
  }),

  // Merge-after-login: union + dedupe by Product id, no quantity/conflict concept (glossary.md — Merge Wishlist).
  http.post(`*${ENDPOINTS.wishlist.merge}`, async ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as { items: Array<{ productId: string }> };
    const merged = mergeAccountWishlist(
      user.id,
      body.items.map((i) => i.productId),
    );
    return HttpResponse.json({ data: resolveProducts(merged) });
  }),

  // Order history (issue #15, read side only) — Customer chỉ xem được Order của chính mình
  // (glossary.md — Customer): `getAccountOrder(s)` never looks outside `user.id`'s own orders, so
  // there's no cross-user data path to guard against, not a permission check bolted on afterward.
  http.get(`*${ENDPOINTS.orders.list}`, ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }
    return HttpResponse.json(getAccountOrders(user.id));
  }),

  http.get(`*${ENDPOINTS.orders.detail(':id')}`, ({ request, params }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const order = getAccountOrder(user.id, Number(params.id));
    if (order === undefined) {
      return errorResponse(404, 'NOT_FOUND', 'Không tìm thấy đơn hàng.');
    }
    return HttpResponse.json(order);
  }),

  // Address book (issue #15) — same per-Customer-only shape as Orders above.
  http.get(`*${ENDPOINTS.addresses.list}`, ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }
    return HttpResponse.json(getAddresses(user.id));
  }),

  http.post(`*${ENDPOINTS.addresses.list}`, async ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as Parameters<typeof createAddress>[1];
    return HttpResponse.json(createAddress(user.id, body), { status: 201 });
  }),

  http.patch(`*${ENDPOINTS.addresses.detail(':id')}`, async ({ request, params }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as Parameters<typeof updateAddress>[2];
    const updated = updateAddress(user.id, String(params.id), body);
    if (updated === undefined) {
      return errorResponse(404, 'NOT_FOUND', 'Không tìm thấy địa chỉ.');
    }
    return HttpResponse.json(updated);
  }),

  http.delete(`*${ENDPOINTS.addresses.detail(':id')}`, ({ request, params }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const deleted = deleteAddress(user.id, String(params.id));
    if (!deleted) {
      return errorResponse(404, 'NOT_FOUND', 'Không tìm thấy địa chỉ.');
    }
    return HttpResponse.json({});
  }),

  http.post(`*${ENDPOINTS.addresses.setDefault(':id')}`, ({ request, params }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const updated = setDefaultAddress(user.id, String(params.id));
    if (updated === undefined) {
      return errorResponse(404, 'NOT_FOUND', 'Không tìm thấy địa chỉ.');
    }
    return HttpResponse.json(updated);
  }),

  // Reservation (issue #16, glossary.md) — created only at Checkout start, never at add-to-cart.
  http.post(`*${ENDPOINTS.checkout.reservations}`, async ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as { items: Array<{ skuId: string; quantity: number }> };
    const result = createReservation(body.items);
    if (!result.ok) {
      return errorResponse(409, 'INSUFFICIENT_STOCK', 'Một sản phẩm trong giỏ hàng không còn đủ tồn kho.');
    }

    return HttpResponse.json({ reservationId: result.reservationId, expiresAt: new Date(result.expiresAt).toISOString() });
  }),

  // Place Order COD (issue #16) — idempotent by `requestKey`, commits the Reservation's stock
  // (Decision #38: Reservation → committed stock at the moment Order is created, no gateway/webhook to
  // wait for), and snapshots each OrderItem's name/variant/price/image at commit time (glossary.md —
  // OrderItem) rather than referencing the live Product/SKU.
  http.post(`*${ENDPOINTS.orders.list}`, async ({ request }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const body = (await request.json()) as {
      fullName: string;
      phoneNumber: string;
      address: string;
      city: string;
      district: string;
      ward: string;
      shippingMethod: 'standard' | 'express';
      note?: string;
      reservationId: string;
      requestKey: string;
    };

    const replay = getOrderByRequestKey(user.id, body.requestKey);
    if (replay !== undefined) {
      return HttpResponse.json(replay, { status: 200 });
    }

    const reservedItems = consumeReservation(body.reservationId);
    if (reservedItems === undefined) {
      return errorResponse(409, 'RESERVATION_EXPIRED', 'Phiên đặt hàng đã hết hạn, vui lòng thử lại.');
    }

    const items = reservedItems
      .flatMap((item) => {
        const match = findProductBySkuId(item.skuId);
        if (match === undefined) return [];
        const variantName = [match.sku.color, match.sku.size].filter((v): v is string => v !== null).join(' / ');
        return [
          {
            product_name: match.product.name,
            variant_name: variantName,
            image: match.product.images.at(0) ?? '',
            price: match.sku.price,
            quantity: item.quantity,
            subtotal: match.sku.price * item.quantity,
            skuId: item.skuId,
          },
        ];
      })
      .map((item, index) => ({ id: index + 1, ...item }));

    const subtotal = items.reduce((sum, item) => sum + item.subtotal, 0);
    const shippingFee = SHIPPING_FEE_BY_METHOD[body.shippingMethod];
    const now = new Date().toISOString();
    const id = allocateOrderId();

    const order = {
      id,
      code: `DH${String(id)}`,
      status: 'PENDING' as const,
      payment_method: 'cod' as const,
      payment_status: 'pending' as const,
      items,
      subtotal,
      shipping_fee: shippingFee,
      total: subtotal + shippingFee,
      address: `${body.address}, ${body.ward}, ${body.district}, ${body.city}`,
      note: body.note ?? '',
      created_at: now,
      updated_at: now,
      delivered_at: null,
    };

    addAccountOrder(user.id, order);
    recordRequestKey(body.requestKey, id);

    return HttpResponse.json(order, { status: 201 });
  }),

  // Cancel (issue #17) — only valid from PENDING/PROCESSING (glossary.md); from PACKED onward this
  // 409s instead of silently no-op'ing, so the FE surfaces a real error rather than a stale UI.
  http.post(`*${ENDPOINTS.orders.cancel(':id')}`, ({ request, params }) => {
    const user = findUserByAccessToken(request.headers.get('authorization'));
    if (user === undefined) {
      return errorResponse(401, 'UNAUTHORIZED', 'Chưa đăng nhập hoặc phiên đã hết hạn.');
    }

    const result = cancelOrderForCustomer(user.id, Number(params.id));
    if (!result.ok) {
      return errorResponse(result.code === 'NOT_FOUND' ? 404 : 409, result.code, result.message);
    }
    return HttpResponse.json(result.order);
  }),
];
