import { act, waitFor } from '@testing-library/react';
import { http, HttpResponse } from 'msw';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { ENDPOINTS } from '@/shared/api/endpoints';
import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { notify } from '@/shared/utils/notification';
import { resetMockAddressDbForTesting } from '@/testing/msw/mocks/address-fixtures';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderHookWithProviders } from '@/testing/render';

import { useSaveAddress } from '@/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/useSaveAddress';
import type { AddressInput } from '@/app/[locale]/(shop)/(protected)/account/_lib/schemas/addresses/address-contract.schema';

const ACCOUNT_USER_ID = 1;
const SEEDED_ADDRESS_ID = 'addr-1'; // Seeded address of user 1 in `address-fixtures.ts`.
const ADDRESS: AddressInput = {
  fullName: 'Jane Doe',
  phone: '0912345678',
  province: 'Ho Chi Minh City',
  district: 'District 1',
  ward: 'Ward 1',
  detail: '1 Main St',
  isDefault: false,
};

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

describe('useSaveAddress in the en locale', () => {
  it('[TC-I18N-002] toasts the English success message after adding an address', async () => {
    const success = vi.spyOn(notify, 'success');
    const { result } = renderHookWithProviders(() => useSaveAddress(), { locale: 'en' });

    act(() => {
      result.current.mutate({ data: ADDRESS });
    });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(success).toHaveBeenCalledWith('Address added');
  });

  it('[TC-I18N-011] toasts the English success message after editing an address', async () => {
    const success = vi.spyOn(notify, 'success');
    const { result } = renderHookWithProviders(() => useSaveAddress(), { locale: 'en' });

    act(() => {
      result.current.mutate({ id: SEEDED_ADDRESS_ID, data: ADDRESS });
    });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(success).toHaveBeenCalledWith('Address updated');
  });

  it('[TC-I18N-003] toasts the English fallback when the response cannot be read', async () => {
    const failure = vi.spyOn(notify, 'error');
    server.use(http.post(`*${ENDPOINTS.addresses.list}`, () => HttpResponse.json({}, { status: 201 })));
    const { result } = renderHookWithProviders(() => useSaveAddress(), { locale: 'en' });

    act(() => {
      result.current.mutate({ data: ADDRESS });
    });

    await waitFor(() => expect(result.current.isError).toBe(true));
    expect(failure).toHaveBeenCalledWith("Couldn't save the address. Please try again.");
  });
});
