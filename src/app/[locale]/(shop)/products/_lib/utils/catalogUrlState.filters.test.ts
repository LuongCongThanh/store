import { expect, it } from 'vitest';

import { hasActiveFilters } from '@/app/[locale]/(shop)/products/_lib/utils/catalogUrlState';

it('ignores empty and category-only queries', () => {
  expect(hasActiveFilters(new URLSearchParams())).toBe(false);
  expect(hasActiveFilters(new URLSearchParams('category=shoes'))).toBe(false);
});

it('counts page sort and price as filters', () => {
  for (const query of ['page=2', 'sortBy=newest', 'category=shoes&minPrice=100', 'maxPrice=500']) {
    expect(hasActiveFilters(new URLSearchParams(query))).toBe(true);
  }
});
