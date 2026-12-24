'use client';

import { useCallback } from 'react';

import { useQuery } from '@tanstack/react-query';
import { useLocale } from 'next-intl';

import { getCategoryTree } from '@/app/[locale]/(shop)/products/_lib/api/catalog';
import { catalogKeys } from '@/app/[locale]/(shop)/products/_lib/queries/catalogKeys';
import type { CategoryData } from '@/app/[locale]/(shop)/products/_lib/queries/catalogQuery';
import { CATALOG_REFERENCE_STALE_TIME, localizeCategoryData, toCategoryData } from '@/app/[locale]/(shop)/products/_lib/queries/catalogQuery';

/**
 * The visible Category tree from the API, plus a flat list for slug lookups and breadcrumbs, with
 * names in the current locale. The cache key has no locale: the cache holds both names.
 */
export function useCategoryTree() {
  const locale = useLocale();
  // Identity ổn định theo locale để TanStack Query giữ kết quả `select` giữa các lần render.
  const select = useCallback((data: CategoryData) => localizeCategoryData(data, locale), [locale]);
  return useQuery({
    queryKey: catalogKeys.categories(),
    queryFn: async () => toCategoryData(await getCategoryTree()),
    staleTime: CATALOG_REFERENCE_STALE_TIME,
    select,
  });
}
