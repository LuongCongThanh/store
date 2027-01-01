import { cancelOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';
import { ApiError } from '@/shared/api/errors/api-error';
import { resetAuthRuntime, registerAuthRuntimeAdapter } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockOrderDbForTesting, setOrderStatusForTesting } from '@/testing/msw/mocks/order-fixtures';
import { server } from '@/testing/msw/msw-server';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';

// Demo account (user id 1), order 1002 is PENDING (order-fixtures.ts seed).
const ACCOUNT_USER_ID = 1;
const PENDING_ORDER_ID = '1002';

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
});
afterAll(() => server.close());

beforeEach(() => {
  resetMockOrderDbForTesting();
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});

describe('Cancel — valid/invalid transitions from the Customer view (FE-INT, issue #17)', () => {
  it('cancels a PENDING order', async () => {
    const order = await cancelOrder(PENDING_ORDER_ID);
    expect(order.status).toBe('CANCELLED');
  });

  it('cancels a PROCESSING order', async () => {
    setOrderStatusForTesting(1002, 'PROCESSING');
    const order = await cancelOrder(PENDING_ORDER_ID);
    expect(order.status).toBe('CANCELLED');
  });

  it.each(['PACKED', 'SHIPPED', 'DELIVERED', 'CANCELLED'] as const)('rejects cancelling a %s order', async (status) => {
    setOrderStatusForTesting(1002, status);
    await expect(cancelOrder(PENDING_ORDER_ID)).rejects.toMatchObject({ status: 409 });
  });

  it('404s cancelling an order that does not exist / is not the Customer’s own', async () => {
    await expect(cancelOrder('999999')).rejects.toMatchObject({ status: 404 });
  });

  it('rejects for a signed-out request', async () => {
    resetAuthRuntime();
    await expect(cancelOrder(PENDING_ORDER_ID)).rejects.toBeInstanceOf(ApiError);
  });
});
