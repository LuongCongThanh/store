'use client';

import { useRouter, useSearchParams } from 'next/navigation';

import { useProducts } from '@/app/[locale]/(shop)/products/_lib/queries/useProducts';
import { parseCatalogFilters, parseCatalogOptionFilters, withCatalogPage } from '@/app/[locale]/(shop)/products/_lib/utils/catalogUrlState';

/**
 * PLP/Category listing: parses filters out of the URL, fetches the page, and exposes `onPageChange` as
 * the one place pagination writes back to the URL. `CatalogListingResults` calls it for both
 * `CategoryPageClient` (route `categorySlug`) and `ProductsClient` (`?category=`, read once there).
 */
export function useCatalogListing(categorySlugOverride?: string) {
  const router = useRouter();
  const searchParams = useSearchParams();
  const categorySlug = categorySlugOverride ?? searchParams.get('category') ?? undefined;
  const filters = parseCatalogFilters(searchParams);
  const options = parseCatalogOptionFilters(searchParams);

  const query = useProducts(categorySlug, filters, options);

  function onPageChange(page: number): void {
    router.push(`?${withCatalogPage(searchParams, page).toString()}`);
  }

  return { ...query, categorySlug, filters, onPageChange };
}
