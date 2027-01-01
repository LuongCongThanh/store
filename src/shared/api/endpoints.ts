import type { paths } from '@/shared/api/generated/openapi';

/** A path of the pinned Backend contract (`generated/openapi.ts`). */
type ContractPath = keyof paths;

/**
 * Every Backend Endpoint the Storefront calls, as a path without the origin (ADR 0005). Request
 * functions live in the route `_lib/api/` that uses them and take their path from here; the MSW
 * handlers match the same paths.
 *
 * The `contract` paths are checked against the generated `paths`, so a Contract Version that drops
 * one fails `tsc`. The other groups are the legacy mock API that tickets 50–53 replace with
 * contract paths.
 */
export const ENDPOINTS = {
  contract: {
    products: '/api/v1/products',
    productBySlug: '/api/v1/products/slug/{slug}',
    categories: '/api/v1/categories',
    sizes: '/api/v1/sizes',
    colors: '/api/v1/colors',
    authRefresh: '/api/v1/auth/refresh',
  } as const satisfies Record<string, ContractPath>,
  auth: {
    login: '/api/auth/login/',
    register: '/api/auth/register/',
    refresh: '/api/auth/refresh/',
    logout: '/api/auth/logout/',
    forgotPassword: '/api/auth/password/reset/',
    resetPassword: '/api/auth/password/reset/confirm/',
  },
  profile: {
    me: '/api/auth/me/',
    update: '/api/auth/me/update/',
  },
  addresses: {
    list: '/api/addresses/',
    detail: (id: string) => `/api/addresses/${id}/`,
    setDefault: (id: string) => `/api/addresses/${id}/default/`,
  },
  cart: {
    skus: '/api/catalog/skus',
    merge: '/api/cart/merge',
  },
  checkout: {
    reservations: '/api/checkout/reservations',
  },
  orders: {
    list: '/api/orders/',
    detail: (id: string) => `/api/orders/${id}/`,
    cancel: (id: string) => `/api/orders/${id}/cancel/`,
  },
  wishlist: {
    products: '/api/wishlist/products',
    merge: '/api/wishlist/merge',
  },
} as const;
