import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';

import { ProfileClient } from '@/app/[locale]/(shop)/(protected)/account/_lib/components/profile/ProfileClient';
import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderWithProviders } from '@/testing/render';

const ACCOUNT_USER_ID = 1;

beforeAll(() => {
  server.listen({ onUnhandledRequest: 'error' });
});
beforeEach(() => {
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
});
afterAll(() => {
  server.close();
});

describe('Profile form validation', () => {
  it('SF-ACC-01: shows an error on an empty first and last name [TC-FORM-006]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<ProfileClient />);
    await waitFor(() => {
      expect(screen.getByLabelText('Tên')).toHaveValue('Khách');
    });

    await user.clear(screen.getByLabelText('Họ'));
    await user.clear(screen.getByLabelText('Tên'));
    await user.click(screen.getByRole('button', { name: 'Lưu thay đổi' }));

    await waitFor(() => {
      expect(screen.getByLabelText('Họ')).toBeInvalid();
    });
    expect(screen.getByLabelText('Họ')).toHaveAccessibleDescription('Vui lòng nhập họ');
    expect(screen.getByLabelText('Họ')).toBeInvalid();
    expect(screen.getByLabelText('Tên')).toHaveAccessibleDescription('Vui lòng nhập tên');
    expect(screen.getByLabelText('Tên')).toBeInvalid();
  });
});
