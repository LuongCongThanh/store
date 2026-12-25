import { act, renderHook } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { ProductDetail } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import { useVariantSelection } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';

const white = { id: 'c-w', code: 'WHT', name: 'White', hex: '#fff' };
const black = { id: 'c-b', code: 'BLK', name: 'Black', hex: '#000' };
const sizeM = { id: 's-m', code: 'M', name: 'M' };
const sizeL = { id: 's-l', code: 'L', name: 'L' };

function product(overrides: Partial<ProductDetail> = {}): ProductDetail {
  return {
    id: 'p1',
    slug: 'air-max',
    name: 'Air Max',
    description: '',
    categoryId: 'cat',
    gender: 'MEN',
    variants: [
      { id: 'v1', sku: 'a', price: 100, regularPrice: 100, size: sizeM, color: white },
      { id: 'v2', sku: 'b', price: 120, regularPrice: 120, size: sizeL, color: white },
      { id: 'v3', sku: 'c', price: 100, regularPrice: 100, size: sizeM, color: black },
    ],
    images: [
      { id: 'i1', url: '/w1.jpg', colorId: 'c-w', isPrimary: false, altText: null },
      { id: 'i2', url: '/w2.jpg', colorId: 'c-w', isPrimary: true, altText: null },
      { id: 'i3', url: '/b1.jpg', colorId: 'c-b', isPrimary: true, altText: null },
    ],
    ...overrides,
  };
}

describe('useVariantSelection', () => {
  it('resolves a Variant only once both axes are chosen', () => {
    const { result } = renderHook(() => useVariantSelection(product()));
    expect(result.current.selectedVariant).toBeNull();

    act(() => {
      result.current.selectColor('WHT');
    });
    expect(result.current.selectedVariant).toBeNull();

    act(() => {
      result.current.selectSize('L');
    });
    expect(result.current.selectedVariant?.id).toBe('v2');
  });

  it('yields no Variant for a color and size pair that does not exist', () => {
    const { result } = renderHook(() => useVariantSelection(product()));
    act(() => {
      result.current.selectColor('BLK');
      result.current.selectSize('L');
    });
    expect(result.current.selectedVariant).toBeNull();
  });

  describe('gallery images by chosen color (BR-CAT-05)', () => {
    const shared = { id: 'i-s', url: '/shared.jpg', colorId: null, isPrimary: false, altText: null };
    const sharedPrimary = { id: 'i-sp', url: '/shared-primary.jpg', colorId: null, isPrimary: true, altText: null };
    const white1 = { id: 'i-w1', url: '/w1.jpg', colorId: 'c-w', isPrimary: false, altText: null };
    const white2 = { id: 'i-w2', url: '/w2.jpg', colorId: 'c-w', isPrimary: true, altText: null };
    const black1 = { id: 'i-b1', url: '/b1.jpg', colorId: 'c-b', isPrimary: true, altText: null };

    it('[TC-IMG-002] a chosen color shows its own images with the shared ones, primary first', () => {
      const { result } = renderHook(() => useVariantSelection(product({ images: [shared, white1, black1, white2] })));

      act(() => {
        result.current.selectColor('WHT');
      });

      expect(result.current.images.map((image) => image.url)).toEqual(['/w2.jpg', '/shared.jpg', '/w1.jpg']);
    });

    it('[TC-IMG-003] no chosen color shows every image, primary first', () => {
      const { result } = renderHook(() => useVariantSelection(product({ images: [white1, shared, white2, black1] })));

      expect(result.current.colorCode).toBeUndefined();
      expect(result.current.images.map((image) => image.url)).toEqual(['/w2.jpg', '/b1.jpg', '/w1.jpg', '/shared.jpg']);
    });

    it('[TC-IMG-004] a chosen color without its own images shows only the shared images', () => {
      const { result } = renderHook(() => useVariantSelection(product({ images: [white1, shared, sharedPrimary] })));

      act(() => {
        result.current.selectColor('BLK');
      });

      expect(result.current.images.map((image) => image.url)).toEqual(['/shared-primary.jpg', '/shared.jpg']);
    });

    it('[TC-IMG-005] a chosen color without its own images and no shared image falls back to every image', () => {
      const { result } = renderHook(() => useVariantSelection(product({ images: [white1, white2] })));

      act(() => {
        result.current.selectColor('BLK');
      });

      expect(result.current.images.map((image) => image.url)).toEqual(['/w2.jpg', '/w1.jpg']);
    });
  });

  it('pre-selects an axis with a single value and reports the price range', () => {
    const single = product({ variants: [{ id: 'v1', sku: 'a', price: 100, regularPrice: 100, size: sizeM, color: white }] });
    const { result } = renderHook(() => useVariantSelection(single));
    expect(result.current.selectedVariant?.id).toBe('v1');
    expect(result.current.isRange).toBe(false);

    const range = renderHook(() => useVariantSelection(product()));
    expect(range.result.current.minPrice).toBe(100);
    expect(range.result.current.isRange).toBe(true);
  });

  it.each([
    { name: 'two colors and two sizes', variants: product().variants, expected: 'both' },
    {
      name: 'one color and two sizes',
      variants: [
        { id: 'v1', sku: 'a', price: 100, regularPrice: 100, size: sizeM, color: white },
        { id: 'v2', sku: 'b', price: 100, regularPrice: 100, size: sizeL, color: white },
      ],
      expected: 'size',
    },
    {
      name: 'two colors and one size',
      variants: [
        { id: 'v1', sku: 'a', price: 100, regularPrice: 100, size: sizeM, color: white },
        { id: 'v3', sku: 'c', price: 100, regularPrice: 100, size: sizeM, color: black },
      ],
      expected: 'color',
    },
    { name: 'no Variant', variants: [], expected: 'none' },
  ])('asks only for the axes that have a choice: $name -> $expected', ({ variants, expected }) => {
    const { result } = renderHook(() => useVariantSelection(product({ variants })));
    expect(result.current.pickableAxes).toBe(expected);
  });

  it('shows the placeholder when the Product has no images', () => {
    const { result } = renderHook(() => useVariantSelection(product({ images: [] })));
    expect(result.current.images).toEqual([{ url: '/images/products/placeholder.jpg', alt: null }]);
  });

  it('keeps the API alt text with each image', () => {
    const withAlt = product({ images: [{ id: 'i1', url: '/w1.jpg', colorId: 'c-w', isPrimary: true, altText: 'Front view' }] });
    const { result } = renderHook(() => useVariantSelection(withAlt));
    expect(result.current.images).toEqual([{ url: '/w1.jpg', alt: 'Front view' }]);
  });

  it('reports only the sizes that exist in the chosen color', () => {
    const { result } = renderHook(() => useVariantSelection(product()));
    expect([...result.current.availableSizeCodes]).toEqual(['M', 'L']);

    act(() => {
      result.current.selectColor('BLK');
    });
    expect([...result.current.availableSizeCodes]).toEqual(['M']);
  });

  it('clears the size when the new color has no Variant in it, and keeps it otherwise', () => {
    const { result } = renderHook(() => useVariantSelection(product()));
    act(() => {
      result.current.selectColor('WHT');
      result.current.selectSize('L');
    });
    act(() => {
      result.current.selectColor('BLK');
    });
    expect(result.current.sizeCode).toBeUndefined();

    act(() => {
      result.current.selectSize('M');
    });
    act(() => {
      result.current.selectColor('WHT');
    });
    expect(result.current.sizeCode).toBe('M');
    expect(result.current.selectedVariant?.id).toBe('v1');
  });

  it.each([
    {
      name: 'a "from" price range never shows a regular price',
      variants: undefined,
      select: false,
      expected: { price: 100, regularPrice: null, isFrom: true },
    },
    {
      name: 'a resolved Variant on sale shows its regular price',
      variants: [{ id: 'v1', sku: 'a', price: 80, regularPrice: 100, size: sizeM, color: white }],
      select: false,
      expected: { price: 80, regularPrice: 100, isFrom: false },
    },
    {
      name: 'a resolved Variant at its regular price shows none',
      variants: undefined,
      select: true,
      expected: { price: 120, regularPrice: null, isFrom: false },
    },
  ])('$name', ({ variants, select, expected }) => {
    const { result } = renderHook(() => useVariantSelection(product(variants === undefined ? {} : { variants })));
    if (select) {
      act(() => {
        result.current.selectColor('WHT');
        result.current.selectSize('L');
      });
    }
    expect(result.current.priceView).toEqual(expected);
  });
});
