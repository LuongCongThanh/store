import type { components } from '@/shared/api/generated/openapi';

type ProductListItem = components['schemas']['ProductListItemResponseDto'];
type ProductDetail = components['schemas']['StorefrontProductDetailResponseDto'];
type CategoryTreeNode = components['schemas']['CategoryTreeNodeDto'];
type Size = components['schemas']['SizeResponseDto'];
type Color = components['schemas']['ColorResponseDto'];

export interface CatalogProductFixture {
  product: ProductListItem;
  searchTerms: string[];
}

const publishedAt = '2026-01-01T00:00:00.000Z';

/** A Ready-to-Wear Product (ADR 0019 of be-demo): Bespoke off, no garment type or fit. The Storefront does not read these fields yet. */
function readyToWearFields(price: number) {
  return {
    readyToWear: { enabled: true, inStock: true, minPrice: price, maxPrice: price },
    bespoke: { enabled: false, priceFrom: null },
    garmentType: null,
    fit: null,
  } satisfies Pick<ProductListItem, 'readyToWear' | 'bespoke' | 'garmentType' | 'fit'>;
}

/** The detail counterpart of `readyToWearFields`, with no Suit components. */
function readyToWearDetailFields(price: number) {
  return {
    ...readyToWearFields(price),
    bespoke: { enabled: false, options: null, priceFrom: null },
    suitComponents: [],
  } satisfies Pick<ProductDetail, 'readyToWear' | 'bespoke' | 'garmentType' | 'fit' | 'suitComponents'>;
}

interface ProductSeed {
  readonly id: string;
  readonly slug: string;
  readonly name: string;
  readonly categoryId: string;
  readonly gender: ProductListItem['gender'];
  readonly price: number;
  /** Extra unaccented words the harness search matches, e.g. Vietnamese queries typed without diacritics. */
  readonly searchTerms?: readonly string[];
}

const productSeeds: readonly ProductSeed[] = [
  {
    id: 'p-1',
    slug: 'running-shoe-alpha',
    name: 'Running Shoe Alpha',
    categoryId: 'cat-running',
    gender: 'MEN',
    price: 1_200_000,
    searchTerms: ['giay chay bo'],
  },
  { id: 'p-2', slug: 'running-shoe-bolt', name: 'Running Shoe Bolt', categoryId: 'cat-running', gender: 'WOMEN', price: 1_100_000 },
  { id: 'p-3', slug: 'running-shoe-dash-kids', name: 'Running Shoe Dash Kids', categoryId: 'cat-running', gender: 'KIDS', price: 650_000 },
  { id: 'p-4', slug: 'running-shoe-trail', name: 'Running Shoe Trail', categoryId: 'cat-running', gender: 'UNISEX', price: 1_300_000 },
  { id: 'p-5', slug: 'basketball-high-top-court', name: 'Basketball High-Top Court', categoryId: 'cat-basketball', gender: 'MEN', price: 1_800_000 },
  { id: 'p-6', slug: 'basketball-low-top-flex', name: 'Basketball Low-Top Flex', categoryId: 'cat-basketball', gender: 'WOMEN', price: 1_600_000 },
  { id: 'p-7', slug: 'basketball-hoop-kids', name: 'Basketball Hoop Kids', categoryId: 'cat-basketball', gender: 'KIDS', price: 780_000 },
  { id: 'p-8', slug: 'tee-training-core', name: 'Tee Training Core', categoryId: 'cat-tshirts', gender: 'MEN', price: 280_000 },
  { id: 'p-9', slug: 'tee-running-light', name: 'Tee Running Light', categoryId: 'cat-tshirts', gender: 'WOMEN', price: 320_000 },
  { id: 'p-10', slug: 'tee-training-kids', name: 'Tee Training Kids', categoryId: 'cat-tshirts', gender: 'KIDS', price: 180_000 },
  { id: 'p-11', slug: 'tee-basic-kids', name: 'Tee Basic Kids', categoryId: 'cat-tshirts', gender: 'KIDS', price: 150_000 },
  { id: 'p-12', slug: 'tee-unisex-oversized', name: 'Tee Unisex Oversized', categoryId: 'cat-tshirts', gender: 'UNISEX', price: 300_000 },
  { id: 'p-13', slug: 'hoodie-pullover', name: 'Hoodie Pullover', categoryId: 'cat-hoodies', gender: 'MEN', price: 650_000 },
  { id: 'p-14', slug: 'hoodie-zip-up', name: 'Hoodie Zip-Up', categoryId: 'cat-hoodies', gender: 'WOMEN', price: 700_000 },
  { id: 'p-15', slug: 'hoodie-fleece-kids', name: 'Hoodie Fleece Kids', categoryId: 'cat-hoodies', gender: 'KIDS', price: 380_000 },
  { id: 'p-16', slug: 'hoodie-essential-unisex', name: 'Hoodie Essential Unisex', categoryId: 'cat-hoodies', gender: 'UNISEX', price: 620_000 },
  { id: 'p-17', slug: 'backpack-commuter', name: 'Backpack Commuter', categoryId: 'cat-bags', gender: 'UNISEX', price: 950_000 },
  { id: 'p-18', slug: 'backpack-mini', name: 'Backpack Mini', categoryId: 'cat-bags', gender: 'WOMEN', price: 720_000 },
  { id: 'p-19', slug: 'duffel-bag-sport', name: 'Duffel Bag Sport', categoryId: 'cat-bags', gender: 'MEN', price: 880_000 },
  { id: 'p-20', slug: 'backpack-mini-kids', name: 'Backpack Mini Kids', categoryId: 'cat-bags', gender: 'KIDS', price: 420_000 },
  { id: 'p-21', slug: 'cap-snapback', name: 'Cap Snapback', categoryId: 'cat-hats', gender: 'MEN', price: 220_000 },
  { id: 'p-22', slug: 'cap-bucket', name: 'Cap Bucket', categoryId: 'cat-hats', gender: 'WOMEN', price: 200_000 },
  { id: 'p-23', slug: 'beanie-kids', name: 'Beanie Kids', categoryId: 'cat-hats', gender: 'KIDS', price: 130_000 },
  { id: 'p-24', slug: 'sports-socks', name: 'Sports Socks', categoryId: 'cat-accessories', gender: 'UNISEX', price: 90_000 },
];

export const catalogProducts: CatalogProductFixture[] = productSeeds.map(({ id, slug, name, categoryId, gender, price, searchTerms = [] }) => ({
  product: {
    id,
    slug,
    name,
    categoryId,
    gender,
    imageUrl: null,
    maxDiscountPercent: 0,
    maxPrice: price,
    minPrice: price,
    minRegularPrice: price,
    description: null,
    createdAt: publishedAt,
    publishedAt,
    status: 'ACTIVE',
    updatedAt: publishedAt,
    weightGrams: 500,
    ...readyToWearFields(price),
  },
  searchTerms: [...searchTerms],
}));

/** A visible Category node: `name` is the Vietnamese name; `nameEn` stays null unless a translation is given. Images are not read by the Storefront yet. */
function categoryNode(id: string, slug: string, name: string, children: CategoryTreeNode[] = [], nameEn: string | null = null): CategoryTreeNode {
  return { id, slug, name, nameVi: name, nameEn, thumbnailUrl: null, bannerUrl: null, children };
}

export const categoryTree: CategoryTreeNode[] = [
  categoryNode('cat-shoes', 'shoes', 'Shoes', [
    categoryNode('cat-running', 'running', 'Running'),
    categoryNode('cat-basketball', 'basketball', 'Basketball'),
  ]),
  categoryNode('cat-tops', 'tops', 'Tops', [
    categoryNode('cat-tshirts', 't-shirts', 'T-Shirts'),
    categoryNode('cat-hoodies', 'hoodies', 'Hoodies & Sweatshirts'),
  ]),
  categoryNode('cat-bags', 'bags', 'Bags'),
  categoryNode('cat-accessories', 'accessories', 'Accessories', [
    categoryNode('cat-hats', 'hats', 'Hats & Caps'),
    // Ticket 83: một danh mục có bản dịch Anh và một danh mục thiếu bản dịch (BR-CAT-10).
    categoryNode('cat-scarves', 'khan-quang', 'Khăn quàng', [], 'Scarves'),
    categoryNode('cat-belts', 'that-lung', 'Thắt lưng'),
  ]),
];

export const catalogSizes: Size[] = [
  { id: 'size-39', code: '39', name: '39', isHidden: false, sortOrder: 1 },
  { id: 'size-40', code: '40', name: '40', isHidden: false, sortOrder: 2 },
  { id: 'size-42', code: '42', name: '42', isHidden: false, sortOrder: 3 },
];

export const catalogColors: Color[] = [
  { id: 'color-black', code: 'black', name: 'black', hex: '#111111', isHidden: false },
  { id: 'color-white', code: 'white', name: 'white', hex: '#FFFFFF', isHidden: false },
];

const detailVariants: ProductDetail['variants'] = [
  ...['black', 'white'].flatMap((colorCode, colorIndex) =>
    ['39', '40', '41', '42'].map((sizeCode, sizeIndex) => ({
      id: `variant-${String(colorIndex)}-${String(sizeIndex)}`,
      sku: `RUN-${colorCode.toUpperCase()}-${sizeCode}`,
      productId: 'p-1',
      status: 'ACTIVE' as const,
      price: 1_200_000 + sizeIndex * 10_000,
      effectivePrice: 1_200_000 + sizeIndex * 10_000,
      salePrice: null,
      createdAt: publishedAt,
      updatedAt: publishedAt,
      color: {
        id: `color-${colorCode}`,
        code: colorCode,
        name: colorCode,
        hex: colorCode === 'black' ? '#111111' : '#FFFFFF',
      },
      size: { id: `size-${sizeCode}`, code: sizeCode, name: sizeCode },
    })),
  ),
];

/** An image of Product `p-1` at a local path; `colorId: null` is a shared image (BR-CAT-05). */
function productImage(name: string, colorId: string | null, isPrimary: boolean, sortOrder: number): ProductDetail['images'][number] {
  return {
    id: `img-${name}`,
    productId: 'p-1',
    url: `/images/products/e2e/${name}.jpg`,
    storageKey: `products/p-1/${name}.jpg`,
    colorId,
    isPrimary,
    sortOrder,
    altText: null,
    createdAt: publishedAt,
  };
}

export const productDetails: ProductDetail[] = [
  {
    id: 'p-1',
    slug: 'running-shoe-alpha',
    name: 'Running Shoe Alpha',
    description: 'Lightweight running shoes for everyday training.',
    categoryId: 'cat-running',
    gender: 'MEN',
    status: 'ACTIVE',
    publishedAt,
    createdAt: publishedAt,
    updatedAt: publishedAt,
    weightGrams: 500,
    ...readyToWearDetailFields(1_200_000),
    variants: detailVariants,
    // One image per Color and one shared image (`colorId: null`, BR-CAT-05). Local paths: the files do not exist; the gallery only lists them.
    images: [
      productImage('alpha-black', 'color-black', true, 0),
      productImage('alpha-white', 'color-white', true, 1),
      productImage('alpha-sole', null, false, 2),
    ],
  },
  {
    id: 'p-17',
    slug: 'backpack-commuter',
    name: 'Backpack Commuter',
    description: 'A commuter backpack with practical storage.',
    categoryId: 'cat-bags',
    gender: 'UNISEX',
    status: 'ACTIVE',
    publishedAt,
    createdAt: publishedAt,
    updatedAt: publishedAt,
    weightGrams: 700,
    ...readyToWearDetailFields(950_000),
    variants: [],
    images: [],
  },
];
