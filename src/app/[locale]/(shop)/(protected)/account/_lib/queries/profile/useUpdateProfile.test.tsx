import { act, waitFor } from '@testing-library/react';
import { http, HttpResponse } from 'msw';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { ENDPOINTS } from '@/shared/api/endpoints';
import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { notify } from '@/shared/utils/notification';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderHookWithProviders } from '@/testing/render';

import { useUpdateProfile } from '@/app/[locale]/(shop)/(protected)/account/_lib/queries/profile/useUpdateProfile';

const ACCOUNT_USER_ID = 1;

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
  vi.restoreAllMocks();
});
afterAll(() => server.close());

beforeEach(() => {
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});

describe('useUpdateProfile in the en locale', () => {
  it('[TC-I18N-004] toasts the English success message after saving the profile', async () => {
    const success = vi.spyOn(notify, 'success');
    const { result } = renderHookWithProviders(() => useUpdateProfile(), { locale: 'en' });

    act(() => {
      result.current.mutate({ firstName: 'Jane' });
    });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(success).toHaveBeenCalledWith('Profile updated');
  });

  it('[TC-I18N-005] toasts the English fallback when the response cannot be read', async () => {
    const failure = vi.spyOn(notify, 'error');
    server.use(http.patch(`*${ENDPOINTS.profile.update}`, () => HttpResponse.json({})));
    const { result } = renderHookWithProviders(() => useUpdateProfile(), { locale: 'en' });

    act(() => {
      result.current.mutate({ firstName: 'Jane' });
    });

    await waitFor(() => expect(result.current.isError).toBe(true));
    expect(failure).toHaveBeenCalledWith("Couldn't update your profile. Please try again.");
  });
});
