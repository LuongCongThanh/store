import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { renderHook, waitFor } from '@testing-library/react';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { resetAuthRuntime, registerAuthRuntimeAdapter } from '@/shared/api/legacy/http';
import { encodeAccessToken } from '@/testing/msw/mocks/auth-fixtures';
import { resetMockCatalogStockForTesting } from '@/testing/msw/mocks/catalog-fixtures';
import { resetMockReservationsForTesting } from '@/testing/msw/mocks/reservation-fixtures';
import { server } from '@/testing/msw/msw-server';
import { TestIntlProvider, type TestLocale } from '@/testing/render';

import { useReservation } from '@/app/[locale]/(shop)/(protected)/checkout/_lib/queries/useReservation';
import type { CartLine } from '@/app/[locale]/(shop)/cart/_lib/hooks/useCart';

// Real seeded SKUs from `src/testing/msw/mocks/catalog-fixtures.ts`.
const SKU_HIGH_STOCK = 'p-1-0-0'; // stock 14
const SKU_LOW_STOCK = 'p-1-0-2'; // stock 4
const ACCOUNT_USER_ID = 1;

function cartLine(skuId: string, quantity: number): CartLine {
  return { skuId, quantity, price: 0, stock: 0, name: '', image: null, color: null, size: null };
}

function renderReservation(items: CartLine[], locale: TestLocale = 'vi') {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false, gcTime: 0 } } });
  return renderHook(({ items: hookItems }: { items: CartLine[] }) => useReservation(hookItems), {
    initialProps: { items },
    wrapper: ({ children }) => (
      <TestIntlProvider locale={locale}>
        <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
      </TestIntlProvider>
    ),
  });
}

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  server.resetHandlers();
  resetAuthRuntime();
});
afterAll(() => server.close());

beforeEach(() => {
  resetMockReservationsForTesting();
  resetMockCatalogStockForTesting();
  registerAuthRuntimeAdapter({
    getAccessToken: () => encodeAccessToken({ sub: ACCOUNT_USER_ID, exp: Date.now() + 60_000 }),
    refreshSession: () => Promise.reject(new Error('not used in this test')),
  });
});

describe('useReservation (checkout, issue #16)', () => {
  it('stays idle (no reservationId, not pending) for an empty cart', () => {
    const { result } = renderReservation([]);

    expect(result.current).toEqual({ reservationId: null, isPending: false, error: null });
  });

  it('reserves the given items exactly once and resolves a reservationId', async () => {
    const { result } = renderReservation([cartLine(SKU_HIGH_STOCK, 2)]);

    expect(result.current.isPending).toBe(true);
    await waitFor(() => expect(result.current.reservationId).not.toBeNull());
    expect(result.current.error).toBeNull();
  });

  it('surfaces a translated error when the requested quantity exceeds stock', async () => {
    const { result } = renderReservation([cartLine(SKU_LOW_STOCK, 999)]);

    await waitFor(() => expect(result.current.error).not.toBeNull());
    expect(result.current.reservationId).toBeNull();
    expect(result.current.isPending).toBe(false);
  });

  it('does not re-reserve when the item set is unchanged across re-renders', async () => {
    const { result, rerender } = renderReservation([cartLine(SKU_HIGH_STOCK, 1)]);
    await waitFor(() => expect(result.current.reservationId).not.toBeNull());
    const firstReservationId = result.current.reservationId;

    rerender({ items: [cartLine(SKU_HIGH_STOCK, 1)] });

    // Same itemsKey → same query → no new network call, same reservation.
    expect(result.current.reservationId).toBe(firstReservationId);
  });

  it('reserves again when the item set actually changes', async () => {
    const { result, rerender } = renderReservation([cartLine(SKU_HIGH_STOCK, 1)]);
    await waitFor(() => expect(result.current.reservationId).not.toBeNull());
    const firstReservationId = result.current.reservationId;

    rerender({ items: [cartLine(SKU_HIGH_STOCK, 2)] });

    await waitFor(() => expect(result.current.reservationId).not.toBe(firstReservationId));
  });
});

describe('useReservation in the en locale', () => {
  it('[TC-I18N-009] surfaces the English fallback when the reservation fails without an API error', async () => {
    // Lỗi HTTP nào cũng thành ApiError (giữ message backend); lỗi ngoài HTTP mới rơi vào fallback.
    registerAuthRuntimeAdapter({
      getAccessToken: () => {
        throw new Error('session store unavailable');
      },
      refreshSession: () => Promise.reject(new Error('not used in this test')),
    });
    const { result } = renderReservation([cartLine(SKU_HIGH_STOCK, 1)], 'en');

    await waitFor(() => expect(result.current.error).not.toBeNull());
    expect(result.current.error).toBe("Couldn't reserve your items. Please try again.");
  });
});
