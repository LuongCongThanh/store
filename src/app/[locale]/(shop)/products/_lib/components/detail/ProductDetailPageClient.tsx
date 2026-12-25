'use client';

import Link from 'next/link';

import { ChevronRight } from 'lucide-react';
import { useTranslations } from 'next-intl';

import type { CategoryEntry, ProductDetail } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import { ProductDetailTabs } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductDetailTabs';
import { ProductGallery } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductGallery';
import { ProductInfoPanel } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductInfoPanel';
import { VestDesigner } from '@/app/[locale]/(shop)/products/_lib/components/detail/VestDesigner';
import { CatalogProductGrid } from '@/app/[locale]/(shop)/products/_lib/components/listing/CatalogProductGrid';
import { CatalogGridSkeleton, ProductDetailSkeleton } from '@/app/[locale]/(shop)/products/_lib/components/shared/ProductSkeletons';
import { useCustomFabric } from '@/app/[locale]/(shop)/products/_lib/hooks/useCustomFabric';
import { useSupportsWebGL2 } from '@/app/[locale]/(shop)/products/_lib/hooks/useSupportsWebGL2';
import { useVariantSelection } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';
import { useVestDesign } from '@/app/[locale]/(shop)/products/_lib/hooks/useVestDesign';
import { useCategoryTree } from '@/app/[locale]/(shop)/products/_lib/queries/useCategoryTree';
import { useProduct } from '@/app/[locale]/(shop)/products/_lib/queries/useProduct';
import { useRelatedProducts } from '@/app/[locale]/(shop)/products/_lib/queries/useRelatedProducts';
import { getCategoryTrail } from '@/app/[locale]/(shop)/products/_lib/utils/categoryTree';
import { DEFAULT_CLOTH_HEX, isVestCategoryTrail } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { Button } from '@/shared/components/Button';
import { PageShell } from '@/shared/components/PageShell';
import { QueryState } from '@/shared/components/QueryState';
import { SectionHeading } from '@/shared/components/SectionHeading';

interface ProductDetailPageClientProps {
  readonly slug: string;
  readonly locale: string;
}

/** Client-driven like `CategoryPageClient` (Decision #87); the Product is read from the API by slug. */
export function ProductDetailPageClient({ slug, locale }: ProductDetailPageClientProps): React.JSX.Element {
  const t = useTranslations('common');
  const tProduct = useTranslations('product');
  const { data: product, isLoading, isError, error, refetch } = useProduct(slug);

  return (
    <PageShell.Browse className="min-h-screen pt-4 pb-28 sm:pt-8 lg:pb-24">
      <QueryState
        isLoading={isLoading}
        error={isError ? error : null}
        onRetry={refetch}
        loadingFallback={<ProductDetailSkeleton />}
        loadingLabel={t('loading')}
        errorTitle={tProduct('loadError')}
        // Không hiện error.message thô (ví dụ "Request timed out"): luôn là câu đã dịch.
        errorDescription={t('errorDescription')}
        errorFallbackDescription={t('errorDescription')}
        retryLabel={t('retry')}
        errorAction={
          <Button asChild variant="outline">
            <Link href={`/${locale}/products`}>{tProduct('detail.browseProducts')}</Link>
          </Button>
        }
      >
        {product !== undefined && product !== null ? (
          <ProductDetailContent key={product.id} product={product} slug={slug} locale={locale} />
        ) : (
          <ProductNotFound locale={locale} />
        )}
      </QueryState>
    </PageShell.Browse>
  );
}

function ProductNotFound({ locale }: { readonly locale: string }): React.JSX.Element {
  const t = useTranslations('product.detail');

  return (
    <div className="flex min-h-100 flex-col items-center justify-center gap-3 text-center">
      <h1 className="text-2xl font-bold tracking-tight">{t('notFoundTitle')}</h1>
      <p className="text-muted-foreground max-w-sm">{t('notFoundDescription')}</p>
      <Button asChild className="mt-3">
        <Link href={`/${locale}/products`}>{t('browseProducts')}</Link>
      </Button>
    </div>
  );
}

/** The Product's Category chain from the cached tree; empty until the tree has loaded or when unknown. */
function useCategoryTrailOf(categoryId: string): CategoryEntry[] {
  const { data } = useCategoryTree();
  const category = data?.flat.find((entry) => entry.id === categoryId);
  return data === undefined || category === undefined ? [] : getCategoryTrail(data.flat, category.slug);
}

function ProductBreadcrumb({
  product,
  trail,
  locale,
}: {
  readonly product: ProductDetail;
  readonly trail: readonly CategoryEntry[];
  readonly locale: string;
}): React.JSX.Element {
  const t = useTranslations('product.detail');
  const linkClass = 'hover:text-foreground focus-visible:ring-ring rounded-sm transition-colors focus-visible:ring-2 focus-visible:outline-none';
  const separator = <ChevronRight aria-hidden="true" className="size-3.5 shrink-0" />;

  return (
    <nav aria-label={t('breadcrumbLabel')} className="text-muted-foreground mb-4 text-sm sm:mb-8">
      <ol className="flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1">
        <li>
          <Link href={`/${locale}/home`} className={linkClass}>
            {t('home')}
          </Link>
        </li>
        <li className="flex items-center gap-1.5">
          {separator}
          <Link href={`/${locale}/products`} className={linkClass}>
            {t('products')}
          </Link>
        </li>
        {trail.map((category) => (
          <li key={category.id} className="flex items-center gap-1.5">
            {separator}
            <Link href={`/${locale}/categories/${category.slug}`} className={linkClass}>
              {category.name}
            </Link>
          </li>
        ))}
        {/* Điện thoại đã có h1 ngay dưới ảnh, nên mục hiện tại (cùng dấu phân cách của nó) được ẩn. */}
        <li className="text-foreground flex min-w-0 items-center gap-1.5 max-sm:hidden">
          {separator}
          <span aria-current="page" className="line-clamp-1">
            {product.name}
          </span>
        </li>
      </ol>
    </nav>
  );
}

function ProductDetailContent({
  product,
  slug,
  locale,
}: {
  readonly product: ProductDetail;
  readonly slug: string;
  readonly locale: string;
}): React.JSX.Element {
  const t = useTranslations('product.detail');
  const selection = useVariantSelection(product);
  const vestDesign = useVestDesign();
  const customFabric = useCustomFabric();
  const trail = useCategoryTrailOf(product.categoryId);
  // Mô hình 3D và trình thiết kế chỉ minh hoạ áo vest; túi, giày, sơ mi chỉ có ảnh.
  const isVest = isVestCategoryTrail(trail);
  const canDesignIn3D = useSupportsWebGL2() && isVest;
  const clothHex = selection.selectedColor?.hex ?? null;
  const { related, isLoading: isRelatedLoading } = useRelatedProducts(product.categoryId, slug);

  return (
    <>
      <ProductBreadcrumb product={product} trail={trail} locale={locale} />

      {/*
        DOM order is the phone's reading order: gallery → name, price and buy → designer → description.
        Desktop puts the designer and the description under the gallery, so the sticky decision pane
        (spanning every row) stays beside the reader the whole way down.
      */}
      <div className="grid grid-cols-1 gap-8 lg:grid-cols-12 lg:items-start lg:gap-x-12 lg:gap-y-4">
        <div className="lg:col-span-7 lg:row-start-1">
          {/* Re-mounts per color so the gallery starts at that color's first image. */}
          <ProductGallery
            key={selection.colorCode ?? 'all'}
            images={selection.images}
            name={product.name}
            color3D={clothHex}
            design={vestDesign.design}
            fabricImageUrl={customFabric.fabric?.url ?? null}
            isVest={isVest}
          />
        </div>

        <div className="lg:col-span-5 lg:col-start-8 lg:row-span-3 lg:row-start-1 lg:self-stretch">
          <ProductInfoPanel product={product} selection={selection} />
        </div>

        {/* Không có WebGL2 thì không có mô hình để xem trước. */}
        {canDesignIn3D ? (
          <div className="lg:col-span-7 lg:col-start-1 lg:row-start-2">
            <VestDesigner {...vestDesign} customFabric={customFabric} clothHex={clothHex ?? DEFAULT_CLOTH_HEX} />
          </div>
        ) : null}

        <section className="lg:col-span-7 lg:col-start-1 lg:row-start-3 lg:mt-10" aria-label={t('descriptionHeading')}>
          <ProductDetailTabs description={product.description} sku={selection.selectedVariant?.sku ?? null} />
        </section>
      </div>

      {isRelatedLoading || related.length > 0 ? (
        <section className="mt-20 border-t pt-12">
          <div className="mb-8">
            <SectionHeading title={t('relatedHeading')} />
          </div>
          {isRelatedLoading ? <CatalogGridSkeleton count={4} /> : <CatalogProductGrid products={related} />}
        </section>
      ) : null}
    </>
  );
}
