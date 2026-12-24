import { screen, within } from '@testing-library/react';
import { http, HttpResponse } from 'msw';
import { NextIntlClientProvider } from 'next-intl';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { CategoryPageClient } from '@/app/[locale]/(shop)/categories/_lib/components/CategoryPageClient';
import enCommon from '@/lang/en/common.json';
import enProduct from '@/lang/en/product.json';
import viCommon from '@/lang/vi/common.json';
import viProduct from '@/lang/vi/product.json';
import { server } from '@/testing/msw/msw-server';
import { renderWithProviders } from '@/testing/render';

vi.mock('next/navigation', () => ({
  usePathname: () => '/en/categories/khan-quang',
  useRouter: () => ({ push: vi.fn() }),
  useSearchParams: () => new URLSearchParams(),
}));

const MESSAGES = { vi: { common: viCommon, product: viProduct }, en: { common: enCommon, product: enProduct } } as const;

function categoryDto(slug: string, nameVi: string, nameEn: string | null, children: unknown[] = []) {
  return { id: slug, slug, name: nameVi, nameVi, nameEn, thumbnailUrl: null, bannerUrl: null, children };
}

beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
beforeEach(() => {
  server.use(
    http.get('*/api/v1/categories', () =>
      HttpResponse.json([
        categoryDto('phu-kien', 'Phụ kiện', 'Accessories', [
          categoryDto('khan-quang', 'Khăn quàng', 'Scarves'),
          categoryDto('that-lung', 'Thắt lưng', null),
        ]),
      ]),
    ),
    http.get('*/api/v1/products', () => HttpResponse.json({ data: [], meta: { page: 1, total: 0, totalPages: 0 } })),
    http.get('*/api/v1/sizes', () => HttpResponse.json([])),
    http.get('*/api/v1/colors', () => HttpResponse.json([])),
  );
});
afterEach(() => server.resetHandlers());
afterAll(() => server.close());

function renderCategory(slug: string, locale: 'vi' | 'en') {
  return renderWithProviders(
    <NextIntlClientProvider locale={locale} messages={MESSAGES[locale]}>
      <CategoryPageClient slug={slug} />
    </NextIntlClientProvider>,
  );
}

describe('CategoryPageClient (SF-I18N-01)', () => {
  it('[TC-CAT-005] shows the English title, breadcrumb and category tree for a translated category in en', async () => {
    renderCategory('khan-quang', 'en');

    expect(await screen.findByRole('heading', { level: 1, name: 'Scarves' })).toBeVisible();
    const breadcrumb = screen.getByRole('navigation', { name: 'Breadcrumb' });
    expect(breadcrumb).toHaveTextContent(/^HomeCategoriesAccessoriesScarves$/);
    const tree = screen.getByRole('navigation', { name: 'Categories' });
    expect(within(tree).getByRole('button', { name: 'Accessories' })).toBeVisible();
  });

  it('[TC-CAT-006] falls back to the Vietnamese name for an untranslated category in en', async () => {
    renderCategory('that-lung', 'en');

    expect(await screen.findByRole('heading', { level: 1, name: 'Thắt lưng' })).toBeVisible();
    expect(screen.getByRole('navigation', { name: 'Breadcrumb' })).toHaveTextContent(/^HomeCategoriesAccessoriesThắt lưng$/);
  });

  it('[TC-CAT-007] reports an unknown category in English', async () => {
    renderCategory('khong-co', 'en');

    expect(await screen.findByRole('heading', { level: 1, name: 'Category not found' })).toBeVisible();
    expect(screen.getByText("The category you're looking for doesn't exist.")).toBeVisible();
  });

  it('[TC-CAT-008] keeps the Vietnamese title and breadcrumb in vi', async () => {
    renderCategory('khan-quang', 'vi');

    expect(await screen.findByRole('heading', { level: 1, name: 'Khăn quàng' })).toBeVisible();
    expect(screen.getByRole('navigation', { name: 'Đường dẫn' })).toHaveTextContent(/^Trang chủDanh mụcPhụ kiệnKhăn quàng$/);
  });
});
