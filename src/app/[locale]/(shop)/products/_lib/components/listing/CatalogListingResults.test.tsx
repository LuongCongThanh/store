import { useEffect, useReducer } from 'react';

import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { http, HttpResponse } from 'msw';
import { NextIntlClientProvider } from 'next-intl';
import { afterAll, afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest';

import { CatalogListingResults } from '@/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults';
import common from '@/lang/en/common.json';
import product from '@/lang/en/product.json';
import { server } from '@/testing/msw/msw-server';
import { renderWithProviders } from '@/testing/render';

const navigation = vi.hoisted(() => ({ push: vi.fn(), params: new URLSearchParams() }));
vi.mock('next/navigation', () => ({
  usePathname: () => '/en/categories/shoes',
  useRouter: () => ({ push: navigation.push }),
  useSearchParams: () => navigation.params,
}));

const products = '*/api/v1/products';
const empty = { data: [], meta: { page: 1, total: 0, totalPages: 0 } };
function listing(page: number) {
  const item = { id: 'a', slug: 'trainer', name: 'Trainer ' + String(page), gender: 'MEN', imageUrl: null, minPrice: 100, maxPrice: 100 };
  return HttpResponse.json({ data: [item], meta: { page, total: 13, totalPages: 2 } });
}

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
beforeEach(() => {
  navigation.params = new URLSearchParams();
  navigation.push.mockReset();
  server.use(
    http.get('*/api/v1/categories', () => HttpResponse.json([{ id: 'c1', slug: 'shoes', name: 'Shoes', children: [] }])),
    http.get(products, () => HttpResponse.json(empty)),
  );
});
afterEach(() => server.resetHandlers());
afterAll(() => server.close());

function EnglishCategory() {
  return (
    <NextIntlClientProvider locale="en" messages={{ common, product }}>
      <CatalogListingResults categorySlug="shoes" />
    </NextIntlClientProvider>
  );
}

it('shows a skeleton then reports the total', async () => {
  server.use(http.get(products, () => listing(1)));
  const { container } = renderWithProviders(<CatalogListingResults header={(total) => <h1>Results {total}</h1>} />);
  expect(screen.getByRole('heading')).toHaveTextContent(/^Results$/);
  // The skeleton replaces the spinner fallback (role="status"), whose icon is also aria-hidden.
  expect(screen.queryByRole('status')).toBeNull();
  expect(container.querySelector('div[aria-hidden="true"]')).toBeInTheDocument();
  expect(await screen.findByRole('heading', { name: 'Results 13' })).toBeVisible();
});

it('retries a failed listing in English', async () => {
  const user = userEvent.setup();
  server.use(http.get(products, () => new HttpResponse(null, { status: 500 }), { once: true }));
  renderWithProviders(<EnglishCategory />);
  expect(await screen.findByText('Could not load products')).toBeVisible();
  await user.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByText('Nothing fits this edit')).toBeVisible();
});

it('hides clear filters without a filter', async () => {
  renderWithProviders(<EnglishCategory />);
  expect(await screen.findByText('Nothing fits this edit')).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Clear filters' })).toBeNull();
});

it('clears filters on the category path', async () => {
  const user = userEvent.setup();
  navigation.params = new URLSearchParams('page=3&category=other');
  let categoryId: string | null = null;
  server.use(
    http.get(products, ({ request }) => {
      categoryId = new URL(request.url).searchParams.get('categoryId');
      return HttpResponse.json(empty);
    }),
  );
  renderWithProviders(<EnglishCategory />);
  await user.click(await screen.findByRole('button', { name: 'Clear filters' }));
  expect(categoryId).toBe('c1');
  expect(navigation.push).toHaveBeenCalledWith('/en/categories/shoes');
});

it('keeps the grid visible while paging', async () => {
  const user = userEvent.setup();
  let finishPage!: () => void;
  const next = new Promise<void>((resolve) => {
    finishPage = resolve;
  });
  server.use(
    http.get(products, async ({ request }) => {
      if (new URL(request.url).searchParams.get('page') === '2') {
        await next;
        return listing(2);
      }
      return listing(1);
    }),
  );
  function Listing() {
    const [, refresh] = useReducer((n: number) => n + 1, 0);
    useEffect(() => {
      navigation.push.mockImplementation((query: string) => {
        navigation.params = new URLSearchParams(query);
        refresh();
      });
    }, []);
    return <CatalogListingResults categorySlug="shoes" />;
  }
  renderWithProviders(<Listing />);
  await user.click(await screen.findByRole('button', { name: 'Trang sau' }));
  expect(navigation.push).toHaveBeenCalledWith('?page=2');
  expect(screen.getByText('Trainer 1').closest('[aria-busy="true"]')).toHaveClass('opacity-55');
  expect(screen.getByText('Đang tải sản phẩm…')).toBeInTheDocument();
  finishPage();
  expect(await screen.findByText('Trainer 2')).toBeVisible();
});
