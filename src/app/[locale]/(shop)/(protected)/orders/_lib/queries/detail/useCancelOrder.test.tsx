import { act, waitFor } from '@testing-library/react';
import { http, HttpResponse } from 'msw';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { ENDPOINTS } from '@/shared/api/endpoints';
import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { notify } from '@/shared/utils/notification';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockOrderDbForTesting } from '@/testing/msw/mocks/order-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderHookWithProviders } from '@/testing/render';

import { useCancelOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useCancelOrder';

const ACCOUNT_USER_ID = 1;
const PENDING_ORDER_ID = '1002'; // Seeded PENDING order of user 1 in `order-fixtures.ts`.

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
  vi.restoreAllMocks();
});
afterAll(() => server.close());

beforeEach(() => {
  resetMockOrderDbForTesting();
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});

describe('useCancelOrder in the en locale', () => {
  it('[TC-I18N-006] toasts the English success message after cancelling a pending order', async () => {
    const success = vi.spyOn(notify, 'success');
    const { result } = renderHookWithProviders(() => useCancelOrder(PENDING_ORDER_ID), { locale: 'en' });

    act(() => {
      result.current.mutate();
    });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(success).toHaveBeenCalledWith('Order cancelled');
  });

  it('[TC-I18N-007] toasts the English fallback when the response cannot be read', async () => {
    const failure = vi.spyOn(notify, 'error');
    server.use(http.post(`*${ENDPOINTS.orders.cancel(':id')}`, () => HttpResponse.json({})));
    const { result } = renderHookWithProviders(() => useCancelOrder(PENDING_ORDER_ID), { locale: 'en' });

    act(() => {
      result.current.mutate();
    });

    await waitFor(() => expect(result.current.isError).toBe(true));
    expect(failure).toHaveBeenCalledWith("Couldn't cancel the order. Please try again.");
  });
});
