import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';

import { AddressesClient } from '@/app/[locale]/(shop)/(protected)/account/_lib/components/addresses/AddressesClient';
import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockAddressDbForTesting } from '@/testing/msw/mocks/address-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderWithProviders } from '@/testing/render';

const ACCOUNT_USER_ID = 1;

beforeAll(() => {
  server.listen({ onUnhandledRequest: 'error' });
});
beforeEach(() => {
  resetMockAddressDbForTesting();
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

describe('Address form validation', () => {
  it('SF-ACC-01: shows an error on every invalid field and keeps the form open [TC-FORM-005]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<AddressesClient />);
    await screen.findByText('Nguyễn Văn A');

    await user.click(screen.getByRole('button', { name: 'Thêm địa chỉ mới' }));
    await user.type(screen.getByLabelText('Số điện thoại'), '12345');
    await user.click(screen.getByRole('button', { name: 'Lưu địa chỉ' }));

    await waitFor(() => {
      expect(screen.getByLabelText('Họ tên người nhận')).toBeInvalid();
    });
    expect(screen.getByLabelText('Họ tên người nhận')).toHaveAccessibleDescription('Họ tên phải có ít nhất 2 ký tự');
    expect(screen.getByLabelText('Họ tên người nhận')).toBeInvalid();
    expect(screen.getByLabelText('Số điện thoại')).toHaveAccessibleDescription('Số điện thoại không hợp lệ (VD: 0912345678)');
    expect(screen.getByLabelText('Số điện thoại')).toBeInvalid();
    expect(screen.getByLabelText('Tỉnh/Thành phố')).toHaveAccessibleDescription('Vui lòng nhập tỉnh/thành phố');
    expect(screen.getByLabelText('Tỉnh/Thành phố')).toBeInvalid();
    expect(screen.getByLabelText('Quận/Huyện')).toHaveAccessibleDescription('Vui lòng nhập quận/huyện');
    expect(screen.getByLabelText('Quận/Huyện')).toBeInvalid();
    expect(screen.getByLabelText('Phường/Xã')).toHaveAccessibleDescription('Vui lòng nhập phường/xã');
    expect(screen.getByLabelText('Phường/Xã')).toBeInvalid();
    expect(screen.getByLabelText('Địa chỉ chi tiết')).toHaveAccessibleDescription('Địa chỉ chi tiết phải có ít nhất 5 ký tự');
    expect(screen.getByLabelText('Địa chỉ chi tiết')).toBeInvalid();
  });
});
