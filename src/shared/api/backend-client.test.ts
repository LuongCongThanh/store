// @vitest-environment node
import { http, HttpResponse } from 'msw';
import { setupServer } from 'msw/node';
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

import { createBackendClient, unwrap } from '@/shared/api/backend-client';
import type { BackendClientOptions } from '@/shared/api/backend-client';
import { createMemorySessionStore } from '@/shared/api/session-store';

const ORIGIN = 'http://shop.test';
const server = setupServer();

beforeAll(() => {
  server.listen({ onUnhandledRequest: 'error' });
});
afterEach(() => {
  server.resetHandlers();
});
afterAll(() => {
  server.close();
});

const unauthorized = () => HttpResponse.json({ statusCode: 401, message: 'Unauthorized', requestId: 'r-401' }, { status: 401 });

/** A sizes endpoint that accepts only `token-new`, recording the Authorization of every call. */
function sizesAcceptingNewToken(seen: Array<string | null>) {
  return http.get(`${ORIGIN}/api/v1/sizes`, ({ request }) => {
    const authorization = request.headers.get('Authorization');
    seen.push(authorization);
    return authorization === 'Bearer token-new' ? HttpResponse.json([]) : unauthorized();
  });
}

/** Far below the 10 s test timeout: a request that should have been canceled fails fast as REQUEST_TIMEOUT. */
const GUARD_TIMEOUT_MS = 1_000;

/** A sizes endpoint that never answers and settles only once its request is aborted. */
function stalledSizes() {
  return http.get(
    `${ORIGIN}/api/v1/sizes`,
    ({ request }) =>
      new Promise<Response>((resolve) => {
        request.signal.addEventListener('abort', () => resolve(HttpResponse.error()), { once: true });
      }),
  );
}

/** A refresh endpoint that answers with `response`, recording each request. */
function refreshEndpoint(calls: Request[], response: () => Response = () => HttpResponse.json({ accessToken: 'token-new' })) {
  return http.post(`${ORIGIN}/api/v1/auth/refresh`, ({ request }) => {
    calls.push(request.clone());
    return response();
  });
}

function client(overrides: Partial<BackendClientOptions> = {}) {
  const session = createMemorySessionStore('token-old');
  const onSessionExpired = vi.fn();
  const api = createBackendClient({ baseUrl: ORIGIN, session, refresh: true, onSessionExpired, ...overrides });
  return { api, session, onSessionExpired };
}

describe('backend client: auth header', () => {
  it('sends a Bearer token when the session has one, and no header when it has none', async () => {
    const seen: Array<string | null> = [];
    server.use(
      http.get(`${ORIGIN}/api/v1/colors`, ({ request }) => {
        seen.push(request.headers.get('Authorization'));
        return HttpResponse.json([]);
      }),
    );

    await client().api.GET('/api/v1/colors');
    await client({ session: createMemorySessionStore() }).api.GET('/api/v1/colors');

    expect(seen).toEqual(['Bearer token-old', null]);
  });
});

describe('backend client: refresh on 401', () => {
  it('refreshes once and retries once with the new token', async () => {
    const seen: Array<string | null> = [];
    const refreshes: Request[] = [];
    server.use(sizesAcceptingNewToken(seen), refreshEndpoint(refreshes));
    const { api, session } = client();

    const sizes = unwrap(await api.GET('/api/v1/sizes'));

    expect(sizes).toEqual([]);
    expect(seen).toEqual(['Bearer token-old', 'Bearer token-new']);
    expect(refreshes).toHaveLength(1);
    expect(session.getAccessToken()).toBe('token-new');
  });

  it('shares one refresh between three concurrent 401s and retries all three', async () => {
    const seen: Array<string | null> = [];
    const refreshes: Request[] = [];
    server.use(sizesAcceptingNewToken(seen), refreshEndpoint(refreshes));
    const { api } = client();

    const results = await Promise.all([api.GET('/api/v1/sizes'), api.GET('/api/v1/sizes'), api.GET('/api/v1/sizes')]);

    expect(results.map((result) => result.response.status)).toEqual([200, 200, 200]);
    expect(refreshes).toHaveLength(1);
    expect(seen.filter((header) => header === 'Bearer token-new')).toHaveLength(3);
  });

  it('throws UNAUTHENTICATED when the retry is still 401, without a second refresh', async () => {
    const refreshes: Request[] = [];
    server.use(http.get(`${ORIGIN}/api/v1/sizes`, unauthorized), refreshEndpoint(refreshes));
    const { api } = client();

    const error = await api
      .GET('/api/v1/sizes')
      .then(unwrap)
      .catch((caught: unknown) => caught);

    expect(error).toMatchObject({ status: 401, code: 'UNAUTHENTICATED', requestId: 'r-401' });
    expect(refreshes).toHaveLength(1);
  });

  it('clears the session and calls onSessionExpired once when the refresh is 401', async () => {
    const refreshes: Request[] = [];
    server.use(http.get(`${ORIGIN}/api/v1/sizes`, unauthorized), refreshEndpoint(refreshes, unauthorized));
    const { api, session, onSessionExpired } = client();

    const error = await api
      .GET('/api/v1/sizes')
      .then(unwrap)
      .catch((caught: unknown) => caught);

    expect(error).toMatchObject({ status: 401, code: 'UNAUTHENTICATED' });
    expect(session.getAccessToken()).toBeNull();
    expect(onSessionExpired).toHaveBeenCalledTimes(1);
  });

  it('keeps the session when the refresh is rate limited, and throws that error', async () => {
    server.use(
      http.get(`${ORIGIN}/api/v1/sizes`, unauthorized),
      refreshEndpoint([], () => HttpResponse.json({ statusCode: 429, message: 'Too many requests' }, { status: 429 })),
    );
    const { api, session, onSessionExpired } = client();

    await expect(api.GET('/api/v1/sizes')).rejects.toMatchObject({ status: 429, code: 'RATE_LIMITED' });
    expect(session.getAccessToken()).toBe('token-old');
    expect(onSessionExpired).not.toHaveBeenCalled();
  });

  it('does not refresh for a 401 on an /api/v1/auth/* path', async () => {
    const refreshes: Request[] = [];
    server.use(http.post(`${ORIGIN}/api/v1/auth/login`, unauthorized), refreshEndpoint(refreshes));
    const { api } = client();

    const result = await api.POST('/api/v1/auth/login', {
      params: { header: { 'X-Client-Surface': 'storefront' } },
      body: { email: 'a@b.c', password: 'wrong' },
    });

    expect(result.response.status).toBe(401);
    expect(refreshes).toHaveLength(0);
  });

  it('sends the refresh without a body and with same-origin credentials', async () => {
    const refreshes: Request[] = [];
    server.use(sizesAcceptingNewToken([]), refreshEndpoint(refreshes));

    await client().api.GET('/api/v1/sizes');

    const [refresh] = refreshes;
    expect(refresh?.credentials).toBe('same-origin');
    expect(refresh?.headers.get('Authorization')).toBeNull();
    expect(await refresh?.text()).toBe('');
  });

  it('resends the same body when it retries a POST', async () => {
    const bodies: unknown[] = [];
    server.use(
      http.post(`${ORIGIN}/api/v1/cart/me/items`, async ({ request }) => {
        bodies.push(await request.json());
        return request.headers.get('Authorization') === 'Bearer token-new' ? HttpResponse.json({ id: 'cart' }, { status: 201 }) : unauthorized();
      }),
      refreshEndpoint([]),
    );
    const body = { variantId: '7f9c24e8-3b1a-4c55-9f0e-2d6b7a8c9e10', quantity: 2 };

    const result = await client().api.POST('/api/v1/cart/me/items', { body });

    expect(result.response.status).toBe(201);
    expect(bodies).toEqual([body, body]);
  });

  it('never refreshes when refresh is disabled', async () => {
    const refreshes: Request[] = [];
    server.use(http.get(`${ORIGIN}/api/v1/sizes`, unauthorized), refreshEndpoint(refreshes));

    const result = await client({ refresh: false }).api.GET('/api/v1/sizes');

    expect(result.response.status).toBe(401);
    expect(refreshes).toHaveLength(0);
  });
});

describe('backend client: failures without a response', () => {
  it('maps a network failure to NETWORK_ERROR and a malformed 2xx body to INVALID_RESPONSE', async () => {
    server.use(
      http.get(`${ORIGIN}/api/v1/sizes`, () => HttpResponse.error()),
      http.get(`${ORIGIN}/api/v1/colors`, () => new HttpResponse('{not json', { status: 200, headers: { 'Content-Type': 'application/json' } })),
    );
    const { api } = client();

    await expect(api.GET('/api/v1/sizes')).rejects.toMatchObject({ status: 0, code: 'NETWORK_ERROR' });
    await expect(api.GET('/api/v1/colors')).rejects.toMatchObject({ status: 200, code: 'INVALID_RESPONSE' });
  });

  it('maps its own timeout to REQUEST_TIMEOUT and a caller abort to REQUEST_CANCELED', async () => {
    server.use(stalledSizes());

    await expect(client({ timeoutMs: 20 }).api.GET('/api/v1/sizes')).rejects.toMatchObject({ status: 0, code: 'REQUEST_TIMEOUT' });

    // The guard timeout turns a lost cancel into a wrong code instead of a hang.
    const controller = new AbortController();
    const pending = client({ timeoutMs: GUARD_TIMEOUT_MS }).api.GET('/api/v1/sizes', { signal: controller.signal });
    controller.abort();
    await expect(pending).rejects.toMatchObject({ status: 0, code: 'REQUEST_CANCELED' });
  });

  it.each([
    { reason: undefined, label: 'the default reason' },
    { reason: 'navigated away', label: 'a reason that is not an Error' },
  ])('maps a signal aborted before the request starts to REQUEST_CANCELED, with $label', async ({ reason }) => {
    server.use(stalledSizes());
    const controller = new AbortController();
    controller.abort(reason);

    await expect(client({ timeoutMs: GUARD_TIMEOUT_MS }).api.GET('/api/v1/sizes', { signal: controller.signal })).rejects.toMatchObject({
      status: 0,
      code: 'REQUEST_CANCELED',
    });
  });

  it('ends on its timeout or a caller abort even when the fetch never sees the abort', async () => {
    const deafFetch = vi.fn<typeof fetch>(() => new Promise<never>(() => undefined));

    await expect(client({ timeoutMs: 20, fetch: deafFetch }).api.GET('/api/v1/sizes')).rejects.toMatchObject({ status: 0, code: 'REQUEST_TIMEOUT' });

    const controller = new AbortController();
    const pending = client({ timeoutMs: GUARD_TIMEOUT_MS, fetch: deafFetch }).api.GET('/api/v1/sizes', { signal: controller.signal });
    controller.abort();
    await expect(pending).rejects.toMatchObject({ status: 0, code: 'REQUEST_CANCELED' });
    expect(deafFetch).toHaveBeenCalledTimes(2);
  });
});
