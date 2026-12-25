import { toCategory, toColors, toDetail, toProductListParams, toProductPage, toSizes } from '@/app/[locale]/(shop)/products/_lib/api/catalog.mapper';
import type { BackendClient } from '@/shared/api/backend-client';
import { unwrap } from '@/shared/api/backend-client';
import { ENDPOINTS } from '@/shared/api/endpoints';

/*
 * Storefront view of the be-demo catalog. `catalog.mapper.ts` maps the generated OpenAPI DTOs into
 * these shapes, so UI code never imports a DTO.
 */

/** Who a Product is for (BR-CAT-14). Filtering MEN or WOMEN also returns UNISEX. */
export type Gender = 'MEN' | 'WOMEN' | 'KIDS' | 'UNISEX';
export const GENDERS: readonly Gender[] = ['MEN', 'WOMEN', 'KIDS', 'UNISEX'];

export type CatalogSort = 'newest' | 'price_asc' | 'price_desc';

/** A Category with its visible children, ordered as the API returns them. */
export interface CategoryNode {
  readonly id: string;
  readonly slug: string;
  /** Vietnamese name (`nameVi`), the fallback for every locale. */
  readonly name: string;
  /** English name; absent when the Category has no English translation. */
  readonly nameEn?: string;
  readonly children: readonly CategoryNode[];
}

/** Flat entry for slug lookups and breadcrumbs. */
export interface CategoryEntry {
  readonly id: string;
  readonly slug: string;
  readonly name: string;
  readonly parentId: string | null;
}

export interface SizeOption {
  readonly id: string;
  readonly code: string;
  readonly name: string;
}

export interface ColorOption {
  readonly id: string;
  readonly code: string;
  readonly name: string;
  readonly hex: string;
}

/** A card in a listing. Prices are integer VND over the Product's active Variants. */
export interface ProductSummary {
  readonly id: string;
  readonly slug: string;
  readonly name: string;
  readonly gender: Gender;
  readonly imageUrl: string | null;
  readonly minPrice: number;
  readonly maxPrice: number;
}

export interface ProductPage {
  readonly data: readonly ProductSummary[];
  readonly meta: { readonly page: number; readonly total: number; readonly totalPages: number };
}

export interface ProductQuery {
  readonly page?: number;
  readonly limit?: number;
  readonly categoryId?: string;
  readonly q?: string;
  readonly gender?: readonly Gender[];
  readonly size?: readonly string[];
  readonly color?: readonly string[];
  readonly minPrice?: number;
  readonly maxPrice?: number;
  readonly sort?: CatalogSort;
}

export interface ProductVariant {
  readonly id: string;
  readonly sku: string;
  /** What the Shopper pays: the Backend's effective price, the running Sale Price when there is one (BR-PRC-03). */
  readonly price: number;
  /** The price before any Sale Price. */
  readonly regularPrice: number;
  readonly size: SizeOption;
  readonly color: ColorOption;
}

/** Images belong to a Color or to the whole Product (BR-CAT-05); only images with a public URL are kept. */
export interface ProductImage {
  readonly id: string;
  readonly url: string;
  /** The Color the image shows; `null` is a shared image, shown with every Color. */
  readonly colorId: string | null;
  readonly isPrimary: boolean;
  readonly altText: string | null;
}

export interface ProductDetail {
  readonly id: string;
  readonly slug: string;
  readonly name: string;
  readonly description: string;
  readonly categoryId: string;
  readonly gender: Gender;
  readonly variants: readonly ProductVariant[];
  readonly images: readonly ProductImage[];
}

export interface CatalogApi {
  getProducts(query?: ProductQuery): Promise<ProductPage>;
  getProductBySlug(slug: string): Promise<ProductDetail>;
  /** Visible Category tree; roots and children ordered by the back-office sort order. */
  getCategoryTree(): Promise<CategoryNode[]>;
  /** Visible sizes, in display order — the PLP size filter. */
  getSizes(): Promise<SizeOption[]>;
  /** Visible colors — the PLP color filter. */
  getColors(): Promise<ColorOption[]>;
}

/** The one catalog implementation, for the browser and the server alike: the caller picks the client. */
export function createCatalogApi(client: BackendClient): CatalogApi {
  return {
    async getProducts(query = {}) {
      return toProductPage(unwrap(await client.GET(ENDPOINTS.contract.products, { params: { query: toProductListParams(query) } })));
    },
    async getProductBySlug(slug) {
      return toDetail(unwrap(await client.GET(ENDPOINTS.contract.productBySlug, { params: { path: { slug } } })));
    },
    async getCategoryTree() {
      return unwrap(await client.GET(ENDPOINTS.contract.categories)).map(toCategory);
    },
    async getSizes() {
      return toSizes(unwrap(await client.GET(ENDPOINTS.contract.sizes)));
    },
    async getColors() {
      return toColors(unwrap(await client.GET(ENDPOINTS.contract.colors)));
    },
  };
}
