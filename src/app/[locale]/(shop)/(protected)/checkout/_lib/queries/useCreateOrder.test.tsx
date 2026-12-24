import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, renderHook, waitFor } from '@testing-library/react';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { createReservation } from '@/app/[locale]/(shop)/(protected)/checkout/_lib/api/checkout';
import { resetAuthRuntime, registerAuthRuntimeAdapter } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockCatalogStockForTesting } from '@/testing/msw/mocks/catalog-fixtures';
import { resetMockOrderDbForTesting } from '@/testing/msw/mocks/order-fixtures';
import { resetMockReservationsForTesting } from '@/testing/msw/mocks/reservation-fixtures';
import { server } from '@/testing/msw/msw-server';
import { TestIntlProvider, type TestLocale } from '@/testing/render';
import { notify } from '@/shared/utils/notification';

import { readCartItemsForTest, resetCartForTest } from '@/app/[locale]/(shop)/cart/_lib/testing/cart.fixture';
import { useCart } from '@/app/[locale]/(shop)/cart/_lib/hooks/useCart';
import type { CheckoutInput } from '@/app/[locale]/(shop)/(protected)/checkout/_lib/schemas/checkout.schema';
import { useCreateOrder } from '@/app/[locale]/(shop)/(protected)/checkout/_lib/queries/useCreateOrder';

const push = vi.fn();
vi.mock('next/navigation', () => ({ useRouter: () => ({ push }) }));

const SKU = 'p-1-0-0';
const ACCOUNT_USER_ID = 1;
const ADDRESS = {
  fullName: 'Nguyễn Văn A',
  phoneNumber: '0912345678',
  address: '123 ABC',
  city: 'Hà Nội',
  district: 'Q1',
  ward: 'P1',
  shippingMethod: 'standard',
  paymentMethod: 'cod',
} satisfies CheckoutInput;

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
});
afterAll(() => server.close());

beforeEach(() => {
  resetCartForTest();
  resetMockReservationsForTesting();
  resetMockOrderDbForTesting();
  resetMockCatalogStockForTesting();
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});

function renderCreateOrder(reservationId: string | null, locale: TestLocale = 'vi') {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false, gcTime: 0 }, mutations: { retry: false } } });
  return renderHook(
    () => {
      const cart = useCart();
      const createOrder = useCreateOrder(locale, reservationId);
      return { cart, createOrder };
    },
    {
      wrapper: ({ children }) => (
        <TestIntlProvider locale={locale}>
          <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
        </TestIntlProvider>
      ),
    },
  );
}

describe('useCreateOrder (checkout, issue #16)', () => {
  it('rejects without a reservation and leaves the cart untouched', async () => {
    const { result } = renderCreateOrder(null);
    act(() => {
      result.current.cart.addToCart(SKU, 1, 14);
    });

    act(() => {
      result.current.createOrder.mutate(ADDRESS);
    });

    await waitFor(() => expect(result.current.createOrder.isError).toBe(true));
    expect(readCartItemsForTest()).toHaveLength(1);
    expect(push).not.toHaveBeenCalled();
  });

  it('clears the cart through useCart and redirects to the success page once the order is placed', async () => {
    const reservation = await createReservation([{ skuId: SKU, quantity: 1 }]);
    const { result } = renderCreateOrder(reservation.reservationId);
    act(() => {
      result.current.cart.addToCart(SKU, 1, 14);
    });
    await waitFor(() => expect(result.current.cart.items).toHaveLength(1));

    act(() => {
      result.current.createOrder.mutate(ADDRESS);
    });

    await waitFor(() => expect(push).toHaveBeenCalledTimes(1));
    expect(push.mock.calls[0]?.[0]).toMatch(/^\/vi\/checkout\/success\?orderId=\d+$/);
    expect(readCartItemsForTest()).toHaveLength(0);
  });
});

describe('useCreateOrder in the en locale', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('[TC-I18N-008] toasts the English success message once the order is placed', async () => {
    const success = vi.spyOn(notify, 'success');
    const reservation = await createReservation([{ skuId: SKU, quantity: 1 }]);
    const { result } = renderCreateOrder(reservation.reservationId, 'en');
    act(() => {
      result.current.cart.addToCart(SKU, 1, 14);
    });
    await waitFor(() => expect(result.current.cart.items).toHaveLength(1));

    act(() => {
      result.current.createOrder.mutate(ADDRESS);
    });

    await waitFor(() => expect(result.current.createOrder.isSuccess).toBe(true));
    expect(success).toHaveBeenCalledWith('Order placed!');
  });

  it('[TC-I18N-010] toasts the English fallback and reports the missing reservation in English', async () => {
    const failure = vi.spyOn(notify, 'error');
    const { result } = renderCreateOrder(null, 'en');

    act(() => {
      result.current.createOrder.mutate(ADDRESS);
    });

    await waitFor(() => expect(result.current.createOrder.isError).toBe(true));
    expect(failure).toHaveBeenCalledWith("Couldn't place the order. Please try again.");
    expect(result.current.createOrder.error).toMatchObject({ message: "Your items aren't reserved yet. Please try again." });
  });
});
