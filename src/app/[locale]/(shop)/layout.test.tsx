import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';

import ShopLayout from '@/app/[locale]/(shop)/layout';

vi.mock('@/shared/components/Header', () => ({ Header: () => <header /> }));
vi.mock('@/shared/components/Footer', () => ({ Footer: () => <footer /> }));

/** Renders the shop layout and returns its parsed `application/ld+json` block. */
async function renderJsonLd(locale: string): Promise<unknown> {
  const html = renderToStaticMarkup(await ShopLayout({ children: <p>Page</p>, params: Promise.resolve({ locale }) }));
  const container = document.createElement('div');
  container.innerHTML = html;
  const scripts = container.querySelectorAll('script[type="application/ld+json"]');
  expect(scripts).toHaveLength(1);
  return JSON.parse(scripts[0]?.textContent ?? '') as unknown;
}

describe('Shop layout WebSite JSON-LD', () => {
  it.each(['vi', 'en'])('points the %s SearchAction at the search page of the configured site origin', async (locale) => {
    vi.stubEnv('NEXT_PUBLIC_SITE_URL', 'https://shop.example/');

    await expect(renderJsonLd(locale)).resolves.toMatchObject({
      '@type': 'WebSite',
      url: `https://shop.example/${locale}`,
      potentialAction: {
        '@type': 'SearchAction',
        target: `https://shop.example/${locale}/search?q={search_term_string}`,
        'query-input': 'required name=search_term_string',
      },
    });
  });
});
