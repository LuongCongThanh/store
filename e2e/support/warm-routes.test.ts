import type { Server } from 'node:http';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

import { afterEach, describe, expect, it } from 'vitest';

import { warmRoutes } from '@/../e2e/support/warm-routes';

let server: Server | undefined;

/** A server that answers after a moment and records how many requests were open at once. */
async function startServer(status: number): Promise<{ origin: string; paths: string[]; mostOpen: () => number }> {
  const paths: string[] = [];
  let open = 0;
  let mostOpen = 0;
  const started = createServer((request, response) => {
    paths.push(request.url ?? '');
    open += 1;
    mostOpen = Math.max(mostOpen, open);
    setTimeout(() => {
      open -= 1;
      response.statusCode = status;
      response.end('page');
    }, 10);
  });
  server = started;
  await new Promise<void>((resolve) => started.listen(0, '127.0.0.1', resolve));
  const { port } = started.address() as AddressInfo;
  return { origin: `http://127.0.0.1:${String(port)}`, paths, mostOpen: () => mostOpen };
}

afterEach(() => {
  server?.close();
  server = undefined;
});

describe('warmRoutes', () => {
  it('[TC-WARM-001] opens every route of the search flow, one at a time', async () => {
    const { origin, paths, mostOpen } = await startServer(200);

    await warmRoutes(origin);

    expect(paths).toEqual(['/vi/home', '/vi/products', '/vi/search']);
    expect(mostOpen()).toBe(1);
  });

  it('[TC-WARM-002] stops the run and names the route that does not open', async () => {
    const { origin } = await startServer(500);

    await expect(warmRoutes(origin, ['/vi/home'])).rejects.toThrow('Warming /vi/home failed with HTTP 500');
  });
});
