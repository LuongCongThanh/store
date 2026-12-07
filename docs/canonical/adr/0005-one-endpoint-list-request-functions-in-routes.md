---
status: accepted
date: 2026-12-03
implementation: done
supersedes: [0004]
superseded-by: []
---

# One Endpoint list in `src/shared/api`, request functions in the route that owns them

## Bối cảnh

The Storefront keeps every Backend Endpoint (method path, without the origin) in one file, `src/shared/api/endpoints.ts`, and puts every request function (the function that calls an Endpoint and parses its response) in the `_lib/api/` folder of the route that owns the domain. This replaces the endpoint placement of [ADR 0004](0004-backend-code-shared-or-module.md), which kept request functions used by several routes in `src/shared/api/endpoints/`.

## Quyết định

- `src/shared/api/endpoints.ts`: `ENDPOINTS`, grouped by domain. `ENDPOINTS.contract` holds the paths of the pinned contract and is checked with `satisfies Record<string, keyof paths>`, so a Contract Version that drops a path fails `tsc`. The other groups are the legacy mock API that tickets 50–53 replace. The typed client (refresh path) and the MSW handlers read the same object.
- A route's `_lib/api/`: request functions and their DTO mappers. One route uses them: that route. Several routes: the route that owns the domain (catalog in `products`, orders in `orders`, profile and addresses in `account`, auth in `(auth)`); the other routes of the same group import them directly (ADR 0003).
- `src/shared/api/` keeps the clients, `ApiError`, the session store, the generated contract, and `endpoints.ts`. Transport schemas shared by multiple routes or required by shared clients live in `src/shared/api/schemas/`; a route-owned schema lives in that route's `_lib/schemas/` as described by ADR 0004. It holds no request function.

One edge crosses route groups: the `(auth)` session store loads the signed-in Customer's profile with `account/_lib/api/profile.ts`. ESLint gives that file the `cross-group-api` category (`boundaryFiles` in `eslint.boundaries.mjs`); no other file of one group may be imported by the other.

## Các phương án đã cân nhắc

- **Keep ADR 0004: request functions several routes use in `src/shared/api/endpoints/`.** Nothing moves now, but the folder mixes Endpoints and request functions, and a function stays far from the screen that uses it as long as a second route calls it.
- **No hand-written Endpoint list; the generated `paths` is the list.** Nothing to maintain, but the legacy mock paths and the MSW handlers would keep their own copies of each path until tickets 50–53.
- **Wait for tickets 50–53 to move each flow.** Each function moves once, but the structure stays split between two rules until the last of the four tickets.

## Hệ quả

- A Contract Version bump: `pnpm gen:api`, then `tsc` reports the `ENDPOINTS.contract` paths that no longer exist and the request functions in route `_lib/api/` whose types changed.
- Tickets 50–53 add their paths to `ENDPOINTS.contract`, write their request functions in the owning route's `_lib/api/`, and delete the legacy group of `ENDPOINTS` with its MSW handlers once no caller is left.
- `src/shared` still never imports `src/app`; MSW (`src/testing/msw/`) and tests may.
