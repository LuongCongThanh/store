import type { FullConfig } from '@playwright/test';

/** Every route `e2e/search.spec.ts` opens or navigates to. */
const SEARCH_FLOW_ROUTES = ['/vi/home', '/vi/products', '/vi/search'] as const;

/**
 * Compiles the routes before the first test, one after another. `next dev` compiles a route on its
 * first request, which takes longer than `toHaveURL` waits for a navigation. It also rewrites
 * `prerender-manifest.json` for each newly compiled route without a lock, so two routes that compile
 * at the same time can read the file while it is empty ("Unexpected end of JSON input").
 */
export async function warmRoutes(baseURL: string, routes: readonly string[] = SEARCH_FLOW_ROUTES): Promise<void> {
  for (const route of routes) {
    const response = await fetch(new URL(route, baseURL));
    await response.text();
    if (!response.ok) throw new Error(`Warming ${route} failed with HTTP ${String(response.status)}`);
  }
}

export default async function globalSetup(config: FullConfig): Promise<void> {
  const baseURL = config.projects[0]?.use.baseURL;
  if (baseURL === undefined) throw new Error('The Playwright config has no baseURL');
  await warmRoutes(baseURL);
}
