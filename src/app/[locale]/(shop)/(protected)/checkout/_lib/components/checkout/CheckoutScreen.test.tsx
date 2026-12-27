import { cleanup, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { CheckoutScreen } from '@/app/[locale]/(shop)/(protected)/checkout/_lib/components/checkout/CheckoutScreen';
import { replaceCartItems } from '@/app/[locale]/(shop)/cart/_lib/stores/cart.store';
import { registerAuthRuntimeAdapter, resetAuthRuntime } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockReservationsForTesting } from '@/testing/msw/mocks/reservation-fixtures';
import { server } from '@/testing/msw/msw-server';
import { renderWithProviders } from '@/testing/render';

const { push } = vi.hoisted(() => ({ push: vi.fn() }));
vi.mock('next/navigation', () => ({ useRouter: () => ({ push, replace: vi.fn() }) }));

// Seeded in `src/testing/msw/mocks/catalog-fixtures.ts`.
const SKU = 'p-1-0-0';

// Typed, then cleared: the field holds an empty string.
const CLEARED = 'x';
const INVALID_FIELDS = [
  { label: 'Họ và tên', typed: CLEARED, message: 'Vui lòng nhập họ tên' },
  { label: 'Số điện thoại', typed: '12345', message: 'Số điện thoại không hợp lệ (VD: 0912345678 hoặc +84912345678)' },
  { label: 'Địa chỉ cụ thể', typed: 'abc', message: 'Vui lòng nhập địa chỉ' },
  { label: 'Tỉnh / Thành phố', typed: CLEARED, message: 'Vui lòng chọn tỉnh/thành' },
  { label: 'Quận / Huyện', typed: CLEARED, message: 'Vui lòng nhập quận/huyện' },
  { label: 'Phường / Xã', typed: CLEARED, message: 'Vui lòng nhập phường/xã' },
] as const;
const ACCOUNT_USER_ID = 1;

beforeAll(() => {
  server.listen({ onUnhandledRequest: 'error' });
});
beforeEach(() => {
  resetMockReservationsForTesting();
  replaceCartItems([{ skuId: SKU, quantity: 1 }]);
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});
afterEach(() => {
  // Unmount first: emptying the cart re-renders a mounted checkout.
  cleanup();
  replaceCartItems([]);
  server.resetHandlers();
  resetAuthRuntime();
});
afterAll(() => {
  server.close();
});

describe('Checkout form validation', () => {
  it('SF-CHK-01: shows an error on every invalid shipping field and places no order [TC-FORM-007]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<CheckoutScreen locale="vi" />);
    const submit = await screen.findByRole('button', { name: 'Đặt hàng ngay' });
    await waitFor(() => {
      expect(submit).toBeEnabled();
    });

    for (const { label, typed } of INVALID_FIELDS) {
      const input = screen.getByLabelText(label);
      await user.type(input, typed);
      if (typed === CLEARED) await user.clear(input);
    }
    await user.click(submit);

    await waitFor(() => {
      expect(screen.getByLabelText('Họ và tên')).toBeInvalid();
    });
    for (const { label, message } of INVALID_FIELDS) {
      expect(screen.getByLabelText(label)).toHaveAccessibleDescription(message);
      expect(screen.getByLabelText(label)).toBeInvalid();
    }
    expect(push).not.toHaveBeenCalled();
  });
});
