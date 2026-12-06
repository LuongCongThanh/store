---
status: accepted
date: 2026-12-02
implementation: done
supersedes: [0001]
superseded-by: []
---

# Colocate single-route screen code in private route libraries

## Bối cảnh

ADR 0001 keeps the App Router thin and gives business modules ownership, but route-only screen code across the shop routes is easier to maintain beside its route.

## Quyết định

Put code used by only one of `account`, `cart`, `categories`, `checkout`, `home`, `orders`, `products`, `search` or `wishlist` in that route's private `_lib/`, and code used only by the `(auth)` routes in `(auth)/_lib/`, grouped by category (`components/`, `hooks/`, `queries/`, `schemas/`, `utils/`, …). Code several routes share follows the owner-route rule below. Nested routes use their top-level route's `_lib`. This changes code ownership, not URLs, API contracts, authorization or state ownership.

Inside a category, add a feature folder only when that category holds two or more features (for example `account/_lib/queries/{addresses,profile}/`); a category with one feature keeps its files directly (`cart/_lib/components/CartClient.tsx`). A folder that only repeats the route name adds path length and allowlist entries without information. `scripts/route-lib-structure.test.ts` enforces this.

A route group may instead have one shared `_lib` (`(auth)/_lib/`) when its routes share screen code that nothing outside the group uses; its routes then have no `_lib` of their own. `(auth)` does this: the login, register, forgot-password and reset-password forms share `ApiErrorAlert`, `PasswordInput`, `useApiErrorMessage` and the form schemas. The session (`AuthGuard`, `useAuth`, `AuthRuntimeProvider`, the auth store and service) also lives in `(auth)/_lib/`; its `guard/` folder is the one part of `(auth)/_lib` that other groups, layouts and providers may import (the `core-guard` element in `eslint.boundaries.mjs`). `(auth)` stays a separate group from `(shop)` because it renders without the shop header and footer. The same test enforces this rule.

Shop routes that need a signed-in Customer (`account`, `checkout`, `orders`) sit in the `(shop)/(protected)/` route group, whose one layout applies `AuthGuard`. `PROTECTED_PATTERNS` in `src/proxy.ts` stays the server-side check; `src/proxy.test.ts` keeps the two lists in step.

A domain whose code several shop routes share lives in the `_lib` of the route that owns it; there is no `src/modules` any more. The catalog (product queries and keys, listing URL state, filters, `ProductCard`, the SSR prefetch) and the order keys and `getOrderOrNull` live in `products/_lib/`, because `/categories` and `/search` are filtered product listings, `/home` shows products, and orders are bought products; the cart lives in `cart/_lib/` and the wishlist in `wishlist/_lib/`. Other shop routes and the shop layout import those files directly. Code that only one of the other routes uses still goes to that route's `_lib` (`CategoryCard` in `home`, `priceRange` and `variantResolution` in `wishlist`, `useProductSearch` in `search`), and the shop layout's header and navigation stay in `src/shared` (see the exception below). These cross-route imports are a convention: ESLint only keeps route groups apart, and `scripts/check-module-boundaries.ts` no longer has public entries for them.

Exception (decided 2026-12-03): the shop layout's header and navigation stay in `src/shared`: `Header`, `MobileNav` and `DesktopMegaMenu` in `src/shared/components`, `useHeaderSearch` and `useMergeGuestDataOnLogin` in `src/shared/hooks`. They import the cart, the wishlist, the category tree and the session from route `_lib` folders, which `src/shared` otherwise may not do. We keep them in `src/shared` instead of a `(shop)/_lib/` beside `(shop)/layout.tsx`, so that every piece of app chrome (header, footer, error states) sits in one place. ESLint and `scripts/check-module-boundaries.ts` allow these five files, and only these, to import the `(shop)` routes and the `(auth)/_lib/guard` session (their tests may also reach the `(auth)` request functions they mock): they are `SHOP_CHROME_FILES` in `eslint.boundaries.mjs` (the `shop-chrome` file category, its own `import/no-restricted-paths` zones, and `isShopChromeEdge`). Every other file in `src/shared` that imports `src/app` is still an error. A new file joins this list only with a change to this ADR.

## Các phương án đã cân nhắc

Không ghi lại lúc quyết định. Phương án đặt header và navigation trong `(shop)/_lib/` cạnh `(shop)/layout.tsx`: xem ngoại lệ 2026-12-03 ở trên.

## Hệ quả

This supersedes ADR 0001 for the location of screen and domain code: it now lives in route `_lib` folders, not `src/modules`. ADR 0001's dependency direction (app and layouts → shared → integrations) still holds. (Note 2026-12-06: `src/layouts` and `src/integrations` no longer exist (ADR 0004); the direction today is `src/app` and `src/providers` → `src/shared`.)

There is no `src/layouts` any more. The footer and the error, not-found and offline states import nothing from `src/app` and live in `src/shared/components`. `scripts/route-lib-structure.test.ts` checks that `(shop)/_lib`, if one is ever added, holds only `components/` and `hooks/`.
