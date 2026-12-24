import type { CategoryNode, ProductPage, ProductQuery, ProductSummary } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import type { CatalogFilters, CatalogOptionFilters } from '@/app/[locale]/(shop)/products/_lib/utils/catalogUrlState';
import { toApiGender } from '@/app/[locale]/(shop)/products/_lib/utils/catalogUrlState';
import { flattenCategories } from '@/app/[locale]/(shop)/products/_lib/utils/categoryTree';

/**
 * Query policy shared by the browser hooks and the server prefetch, so both write the same key with
 * the same shape. Pure: no React, no browser store, no transport.
 */

/** PLP/Category page size (the URL has no `limit`). */
export const CATALOG_PAGE_SIZE = 12;

/** Categories, sizes and colors change rarely; keep them fresh for 10 minutes (default is 60 s). */
export const CATALOG_REFERENCE_STALE_TIME = 10 * 60_000;

export const NO_OPTION_FILTERS: CatalogOptionFilters = { size: [], color: [] };

/** The data shape under `catalogKeys.categories()`: the tree plus a flat list for slug lookups. */
export function toCategoryData(tree: readonly CategoryNode[]) {
  return { tree, flat: flattenCategories(tree) };
}

export type CategoryData = ReturnType<typeof toCategoryData>;

function localizeCategory(node: CategoryNode): CategoryNode {
  return { id: node.id, slug: node.slug, name: node.nameEn ?? node.name, children: node.children.map(localizeCategory) };
}

/**
 * The Category names a locale reads (BR-CAT-10): English when translated, otherwise Vietnamese. The
 * cache keeps both names, so switching locale re-selects without fetching again.
 */
export function localizeCategoryData(data: CategoryData, locale: string): CategoryData {
  return locale === 'en' ? toCategoryData(data.tree.map(localizeCategory)) : data;
}

/** Resolves a category slug to its id; `undefined` when the slug is not in the tree. */
export function resolveCategoryId(categories: CategoryData | undefined, slug: string): string | undefined {
  return categories?.flat.find((category) => category.slug === slug)?.id;
}

/** URL filters -> the `ProductQuery` that keys and fetches the PLP/Category list. */
export function buildProductListQuery(
  categoryId: string | undefined,
  filters: CatalogFilters,
  options: CatalogOptionFilters = NO_OPTION_FILTERS,
): ProductQuery {
  return {
    page: filters.page,
    limit: CATALOG_PAGE_SIZE,
    sort: filters.sortBy,
    categoryId,
    gender: filters.gender === undefined ? undefined : [toApiGender(filters.gender)],
    size: options.size,
    color: options.color,
    minPrice: filters.minPrice,
    maxPrice: filters.maxPrice,
  };
}

/** Search is the same list call scoped to `q` only (no category, gender, price or PLP options). */
export function buildSearchQuery(q: string, page: number): ProductQuery {
  return { page, limit: CATALOG_PAGE_SIZE, sort: 'newest', q };
}

/** PDP related strip: up to this many other Products of the same Category. */
export const RELATED_LIMIT = 4;

/** One extra row is fetched so the current Product can be dropped and `RELATED_LIMIT` still remain. */
export function buildRelatedQuery(categoryId: string): ProductQuery {
  return { categoryId, limit: RELATED_LIMIT + 1, sort: 'newest' };
}

/** Drops the current Product from a related page and trims it to `RELATED_LIMIT`. */
export function selectRelated(page: ProductPage | undefined, excludeSlug: string): ProductSummary[] {
  return (page?.data ?? []).filter((product) => product.slug !== excludeSlug).slice(0, RELATED_LIMIT);
}

/** Home "new arrivals": the five newest products. Server prefetch and the home section share this key. */
export const HOME_NEW_ARRIVALS_QUERY: ProductQuery = { sort: 'newest', limit: 5 };
