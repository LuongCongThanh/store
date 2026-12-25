import { describe, expect, it } from 'vitest';

import { toCategory, toColors, toDetail, toProductListParams, toProductPage, toSizes } from '@/app/[locale]/(shop)/products/_lib/api/catalog.mapper';
import type { components } from '@/shared/api/generated/openapi';

type Schemas = components['schemas'];
type DetailDto = Schemas['StorefrontProductDetailResponseDto'];
type ImageDto = Schemas['ImageResponseDto'];

const at = '2026-01-01T00:00:00.000Z';

/** A valid detail DTO of a Ready-to-Wear Product with no Variant or image; override what a test reads. */
function detailDto(overrides: Partial<DetailDto> = {}): DetailDto {
  return {
    id: 'p',
    slug: 's',
    name: 'N',
    description: 'd',
    categoryId: 'c',
    gender: 'UNISEX',
    status: 'ACTIVE',
    publishedAt: at,
    createdAt: at,
    updatedAt: at,
    weightGrams: null,
    readyToWear: { enabled: true, inStock: false, minPrice: null, maxPrice: null },
    bespoke: { enabled: false, options: null, priceFrom: null },
    garmentType: null,
    fit: null,
    suitComponents: [],
    variants: [],
    images: [],
    ...overrides,
  };
}

function imageDto(fields: Pick<ImageDto, 'id' | 'url' | 'colorId' | 'isPrimary' | 'altText'>): ImageDto {
  return { productId: 'p', storageKey: `products/p/${fields.id}`, sortOrder: 0, createdAt: at, ...fields };
}

describe('catalog mappers', () => {
  it('maps a paginated list to summaries and meta only', () => {
    const page = toProductPage({
      data: [{ id: 'p1', slug: 's', name: 'N', gender: 'MEN', imageUrl: null, minPrice: 1, maxPrice: 2, extra: 'x' }],
      meta: { page: 2, total: 30, totalPages: 3, limit: 12 },
    } as unknown as Schemas['PaginatedProductListResponseDto']);

    expect(page).toEqual({
      data: [{ id: 'p1', slug: 's', name: 'N', gender: 'MEN', imageUrl: null, minPrice: 1, maxPrice: 2 }],
      meta: { page: 2, total: 30, totalPages: 3 },
    });
  });

  it('maps the category tree recursively', () => {
    const tree = toCategory({
      id: 'a',
      slug: 'a',
      name: 'A',
      children: [{ id: 'b', slug: 'b', name: 'B', children: [] }],
    } as unknown as Schemas['CategoryTreeNodeDto']);

    expect(tree.children[0]?.slug).toBe('b');
  });

  it('keeps only code/name/hex fields of sizes and colors', () => {
    expect(toSizes([{ id: '1', code: 'M', name: 'Medium', sortOrder: 2 }] as unknown as Array<Schemas['SizeResponseDto']>)).toEqual([
      { id: '1', code: 'M', name: 'Medium' },
    ]);
    expect(toColors([{ id: '1', code: 'WHT', name: 'White', hex: '#fff', sortOrder: 1 }] as unknown as Array<Schemas['ColorResponseDto']>)).toEqual([
      { id: '1', code: 'WHT', name: 'White', hex: '#fff' },
    ]);
  });

  it('defaults a null description and drops images without a url', () => {
    const detail = toDetail({
      id: 'p',
      slug: 's',
      name: 'N',
      description: null,
      categoryId: 'c',
      gender: 'UNISEX',
      variants: [],
      images: [
        { id: 'i1', url: null, colorId: 'c1', isPrimary: true, altText: null },
        { id: 'i2', url: 'https://x/y.png', colorId: 'c1', isPrimary: false, altText: 'alt' },
      ],
    } as unknown as Schemas['StorefrontProductDetailResponseDto']);

    expect(detail.description).toBe('');
    expect(detail.images.map((image) => image.id)).toEqual(['i2']);
  });

  it('[TC-IMG-001] keeps an image with a null colorId as a shared image of the Product (BR-CAT-05)', () => {
    const detail = toDetail(
      detailDto({
        images: [
          imageDto({ id: 'i1', url: 'https://x/black.png', colorId: 'c-black', isPrimary: true, altText: null }),
          imageDto({ id: 'i2', url: 'https://x/shared.png', colorId: null, isPrimary: false, altText: 'detail' }),
        ],
      }),
    );

    expect(detail.images).toEqual([
      { id: 'i1', url: 'https://x/black.png', colorId: 'c-black', isPrimary: true, altText: null },
      { id: 'i2', url: 'https://x/shared.png', colorId: null, isPrimary: false, altText: 'detail' },
    ]);
  });

  it('a Variant costs its effective price (Sale Price when one runs) and keeps the regular price (BR-PRC-03)', () => {
    const detail = toDetail({
      id: 'p',
      slug: 's',
      name: 'N',
      description: 'd',
      categoryId: 'c',
      gender: 'UNISEX',
      images: [],
      variants: [
        {
          id: 'v1',
          sku: 'SKU-1',
          price: 1_700_000,
          effectivePrice: 1_200_000,
          salePrice: { price: 1_200_000, endsAt: '2026-12-31T00:00:00.000Z' },
          size: { id: 's1', code: '40', name: '40' },
          color: { id: 'c1', code: 'W', name: 'White', hex: '#fff' },
        },
        {
          id: 'v2',
          sku: 'SKU-2',
          price: 1_500_000,
          effectivePrice: 1_500_000,
          salePrice: null,
          size: { id: 's1', code: '40', name: '40' },
          color: { id: 'c2', code: 'B', name: 'Black', hex: '#000' },
        },
      ],
    } as unknown as Schemas['StorefrontProductDetailResponseDto']);

    expect(detail.variants.map(({ price, regularPrice }) => ({ price, regularPrice }))).toEqual([
      { price: 1_200_000, regularPrice: 1_700_000 },
      { price: 1_500_000, regularPrice: 1_500_000 },
    ]);
  });

  it('builds list params from a ProductQuery', () => {
    expect(toProductListParams({ page: 1, size: ['M'] })).toMatchObject({ page: 1, size: ['M'], q: undefined });
  });
});

describe('category mapper names (BR-CAT-10)', () => {
  function categoryDto(nameVi: string, nameEn: string | null): Schemas['CategoryTreeNodeDto'] {
    return { id: nameVi, slug: nameVi, name: `${nameVi} (legacy)`, nameVi, nameEn, thumbnailUrl: null, bannerUrl: null, children: [] };
  }

  it('[TC-CAT-001] keeps the Vietnamese name and the English translation only when there is one', () => {
    const translated = toCategory({ ...categoryDto('Phụ kiện', null), children: [categoryDto('Khăn quàng', 'Scarves')] });

    expect(translated).toEqual({
      id: 'Phụ kiện',
      slug: 'Phụ kiện',
      name: 'Phụ kiện',
      children: [{ id: 'Khăn quàng', slug: 'Khăn quàng', name: 'Khăn quàng', nameEn: 'Scarves', children: [] }],
    });
  });
});
