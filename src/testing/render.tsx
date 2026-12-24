import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, renderHook, type RenderOptions } from '@testing-library/react';
import { NextIntlClientProvider } from 'next-intl';
import type { AbstractIntlMessages } from 'use-intl';

import enAddress from '@/lang/en/address.json';
import enAuth from '@/lang/en/auth.json';
import enCart from '@/lang/en/cart.json';
import enCheckout from '@/lang/en/checkout.json';
import enCommon from '@/lang/en/common.json';
import enHome from '@/lang/en/home.json';
import enOrder from '@/lang/en/order.json';
import enPayment from '@/lang/en/payment.json';
import enProduct from '@/lang/en/product.json';
import enProfile from '@/lang/en/profile.json';
import enWishlist from '@/lang/en/wishlist.json';
import address from '@/lang/vi/address.json';
import auth from '@/lang/vi/auth.json';
import cart from '@/lang/vi/cart.json';
import checkout from '@/lang/vi/checkout.json';
import common from '@/lang/vi/common.json';
import home from '@/lang/vi/home.json';
import order from '@/lang/vi/order.json';
import payment from '@/lang/vi/payment.json';
import product from '@/lang/vi/product.json';
import profile from '@/lang/vi/profile.json';
import wishlist from '@/lang/vi/wishlist.json';

// Charge toàn bộ namespace thật (không phải `{}`) để component gọi `useTranslations` render
// đúng nội dung catalog thay vì rơi về key thô — khớp với danh sách module ở `src/i18n/request.ts`.
// Cast giống `src/i18n/request.ts`: JSON tĩnh (vd. mảng string trong `home.json`) không khớp hoàn
// toàn index signature của `AbstractIntlMessages`, nhưng đây đúng là shape next-intl chấp nhận runtime.
const MESSAGES = {
  vi: { common, auth, product, cart, order, payment, home, checkout, wishlist, profile, address },
  en: {
    common: enCommon,
    auth: enAuth,
    product: enProduct,
    cart: enCart,
    order: enOrder,
    payment: enPayment,
    home: enHome,
    checkout: enCheckout,
    wishlist: enWishlist,
    profile: enProfile,
    address: enAddress,
  },
} as unknown as Record<TestLocale, AbstractIntlMessages>;

export type TestLocale = 'vi' | 'en';

interface TestIntlProviderProps {
  readonly children: React.ReactNode;
  /** Defaults to `vi`, the storefront's default locale. */
  readonly locale?: TestLocale;
}

/** Intl context with the real catalog of `locale`, for tests of hooks or components that call `useTranslations`. */
export function TestIntlProvider({ children, locale = 'vi' }: TestIntlProviderProps) {
  return (
    <NextIntlClientProvider locale={locale} messages={MESSAGES[locale]}>
      {children}
    </NextIntlClientProvider>
  );
}

function createTestQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0 },
      mutations: { retry: false },
    },
  });
}

function createProviders(locale: TestLocale) {
  const queryClient = createTestQueryClient();
  return function Providers({ children }: { readonly children: React.ReactNode }) {
    return (
      <TestIntlProvider locale={locale}>
        <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
      </TestIntlProvider>
    );
  };
}

export function renderWithProviders(ui: React.ReactElement, options?: RenderOptions) {
  return render(ui, { wrapper: createProviders('vi'), ...options });
}

interface RenderHookWithProvidersOptions {
  /** Defaults to `vi`. */
  readonly locale?: TestLocale;
}

/** Renders a hook inside the real intl catalog of `locale` and a fresh QueryClient without retries. */
export function renderHookWithProviders<TResult>(hook: () => TResult, { locale = 'vi' }: RenderHookWithProvidersOptions = {}) {
  return renderHook(hook, { wrapper: createProviders(locale) });
}
