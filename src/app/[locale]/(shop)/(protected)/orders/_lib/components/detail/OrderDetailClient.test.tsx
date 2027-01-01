import { fireEvent, screen, waitFor } from '@testing-library/react';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { resetAuthRuntime, registerAuthRuntimeAdapter } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockOrderDbForTesting, setOrderStatusForTesting } from '@/testing/msw/mocks/order-fixtures';
import { server } from '@/testing/msw/msw-server';

import { renderWithProviders, TestIntlProvider } from '@/testing/render';
import { OrderDetailClient } from '@/app/[locale]/(shop)/(protected)/orders/_lib/components/detail/OrderDetailClient';

// Demo account (user id 1), order 1002 is seeded PENDING (order-fixtures.ts).
const ACCOUNT_USER_ID = 1;
const ORDER_ID = '1002';

// `renderWithProviders` already wraps with a real-messages `NextIntlClientProvider` — needed since
// OrderDetailClient reads both `useLocale()` and `useTranslations()`.
function renderOrderDetailClient(id: string) {
  return renderWithProviders(<OrderDetailClient id={id} />);
}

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

describe('OrderDetailClient — customer-visible actions per state (FE-INT, issue #17)', () => {
  it('shows "Huỷ đơn hàng" for a PENDING order', async () => {
    renderOrderDetailClient(ORDER_ID);
    expect(await screen.findByRole('button', { name: 'Huỷ đơn hàng' })).toBeInTheDocument();
  });

  it('actually cancels the order when clicked, then hides the button', async () => {
    renderOrderDetailClient(ORDER_ID);
    fireEvent.click(await screen.findByRole('button', { name: 'Huỷ đơn hàng' }));

    await waitFor(() => expect(screen.queryByRole('button', { name: 'Huỷ đơn hàng' })).not.toBeInTheDocument());
  });

  it('hides the cancel action for a PACKED order', async () => {
    setOrderStatusForTesting(1002, 'PACKED');
    renderOrderDetailClient(ORDER_ID);

    await screen.findByText(/Đơn #DH1002/);
    expect(screen.queryByRole('button', { name: 'Huỷ đơn hàng' })).not.toBeInTheDocument();
  });
});

describe('SF-RET-01: OrderDetailClient — return guidance', () => {
  it.each([
    ['vi', 'Đổi trả', /hotline hoặc Zalo trong vòng 7 ngày kể từ khi giao/],
    ['en', 'Returns and exchanges', /hotline or Zalo within 7 days of delivery/],
  ] as const)('TC-RET-001: tells the customer how to return a just DELIVERED order in %s', async (locale, title, policy) => {
    setOrderStatusForTesting(1002, 'DELIVERED');
    renderWithProviders(
      <TestIntlProvider locale={locale}>
        <OrderDetailClient id={ORDER_ID} />
      </TestIntlProvider>,
    );

    expect(await screen.findByRole('heading', { name: title })).toBeInTheDocument();
    expect(screen.getByText(policy)).toBeInTheDocument();
  });

  it('TC-RET-002: shows the same guidance for an order delivered long ago', async () => {
    // Order 1001 is seeded DELIVERED on 2026-07-25.
    renderOrderDetailClient('1001');

    expect(await screen.findByRole('heading', { name: 'Đổi trả' })).toBeInTheDocument();
    expect(screen.getByText(/hotline hoặc Zalo trong vòng 7 ngày kể từ khi giao/)).toBeInTheDocument();
  });

  it.each(['PENDING', 'PROCESSING', 'PACKED', 'SHIPPED', 'CANCELLED'] as const)('TC-RET-003: shows no guidance for a %s order', async (status) => {
    setOrderStatusForTesting(1002, status);
    renderOrderDetailClient(ORDER_ID);

    await screen.findByText(/Đơn #DH1002/);
    expect(screen.queryByRole('heading', { name: 'Đổi trả' })).not.toBeInTheDocument();
  });

  it('TC-RET-004: offers no return request button on a DELIVERED order', async () => {
    setOrderStatusForTesting(1002, 'DELIVERED');
    renderOrderDetailClient(ORDER_ID);

    await screen.findByText(/Đơn #DH1002/);
    expect(screen.queryByRole('button')).not.toBeInTheDocument();
  });
});
