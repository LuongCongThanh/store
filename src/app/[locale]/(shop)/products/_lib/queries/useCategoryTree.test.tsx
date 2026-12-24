import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { renderHook } from '@testing-library/react';
import { NextIntlClientProvider } from 'next-intl';
import { afterAll, afterEach, beforeAll, describe, expect, it } from 'vitest';

import { catalogKeys } from '@/app/[locale]/(shop)/products/_lib/queries/catalogKeys';
import { CATALOG_REFERENCE_STALE_TIME, toCategoryData } from '@/app/[locale]/(shop)/products/_lib/queries/catalogQuery';
import { useCategoryTree } from '@/app/[locale]/(shop)/products/_lib/queries/useCategoryTree';
import { server } from '@/testing/msw/msw-server';

type Locale = 'vi' | 'en';

// Không đăng ký handler nào cho /categories: `onUnhandledRequest: 'error'` làm test đỏ nếu đổi locale gọi lại API.
beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => server.resetHandlers());
afterAll(() => server.close());

describe('useCategoryTree (SF-I18N-01)', () => {
  it('[TC-CAT-004] switches category names with the locale on a filled cache without fetching again', () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: CATALOG_REFERENCE_STALE_TIME } } });
    queryClient.setQueryData(
      catalogKeys.categories(),
      toCategoryData([{ id: 'b', slug: 'khan-quang', name: 'Khăn quàng', nameEn: 'Scarves', children: [] }]),
    );
    let locale: Locale = 'vi';
    // `renderWithProviders` cố định locale "vi"; test cần đổi locale khi rerender trên cùng QueryClient.
    function Providers({ children }: { readonly children: React.ReactNode }) {
      return (
        <NextIntlClientProvider locale={locale} messages={{}}>
          <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
        </NextIntlClientProvider>
      );
    }
    const { result, rerender } = renderHook(() => useCategoryTree(), { wrapper: Providers });
    expect(result.current.data?.flat[0]?.name).toBe('Khăn quàng');

    locale = 'en';
    rerender();

    expect(result.current.data?.flat[0]?.name).toBe('Scarves');
    expect(result.current.isFetching).toBe(false);
  });
});
