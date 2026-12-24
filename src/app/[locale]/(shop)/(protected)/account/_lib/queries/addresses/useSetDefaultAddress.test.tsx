import { act, waitFor } from '@testing-library/react';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { notify } from '@/shared/utils/notification';
import { resetMockAddressDbForTesting } from '@/testing/msw/mocks/address-fixtures';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderHookWithProviders } from '@/testing/render';

import { useSetDefaultAddress } from '@/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useSetDefaultAddress';

const ACCOUNT_USER_ID = 1;
const SEEDED_ADDRESS_ID = 'addr-1'; // Seeded address of user 1 in `address-fixtures.ts`.

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
  vi.restoreAllMocks();
});
afterAll(() => server.close());

beforeEach(() => {
  resetMockAddressDbForTesting();
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});

describe('useSetDefaultAddress in the en locale', () => {
  it('[TC-I18N-014] toasts the English success message after setting the default address', async () => {
    const success = vi.spyOn(notify, 'success');
    const { result } = renderHookWithProviders(() => useSetDefaultAddress(), { locale: 'en' });

    act(() => {
      result.current.mutate(SEEDED_ADDRESS_ID);
    });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(success).toHaveBeenCalledWith('Set as your default address');
  });

  it('[TC-I18N-015] toasts the English fallback when the request fails without an API error', async () => {
    const failure = vi.spyOn(notify, 'error');
    // Lỗi HTTP nào cũng thành ApiError (giữ message backend); lỗi ngoài HTTP mới rơi vào fallback.
    registerAuthRuntimeAdapter({
      getAccessToken: () => {
        throw new Error('session store unavailable');
      },
      refreshSession: () => Promise.reject(new Error('not used in this test')),
    });
    const { result } = renderHookWithProviders(() => useSetDefaultAddress(), { locale: 'en' });

    act(() => {
      result.current.mutate(SEEDED_ADDRESS_ID);
    });

    await waitFor(() => expect(result.current.isError).toBe(true));
    expect(failure).toHaveBeenCalledWith("Couldn't set the default address. Please try again.");
  });
});
