'use client';

import { useSearchParams } from 'next/navigation';

import { useTranslations } from 'next-intl';

import { CatalogListingResults } from '@/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults';

export default function ProductsClient(): React.JSX.Element {
  const tProduct = useTranslations('product');
  const category = useSearchParams().get('category') ?? undefined;
  function renderHeader(total: number | undefined) {
    return (
      <header className="border-border/80 flex flex-col gap-4 border-b pb-7 sm:flex-row sm:items-end sm:justify-between">
        <div className="max-w-xl">
          <p className="text-muted-foreground mb-3 text-[11px] font-bold tracking-[0.18em] uppercase">{tProduct('eyebrow')}</p>
          <h1 className="font-display text-4xl font-semibold tracking-[-0.035em] text-balance sm:text-5xl">
            {category !== undefined ? tProduct('listingCategoryTitle', { category }) : tProduct('listingTitle')}
          </h1>
          <p className="text-muted-foreground mt-3 max-w-lg text-sm leading-6 sm:text-base">
            {category !== undefined ? tProduct('listingCategorySubtitle', { category }) : tProduct('listingSubtitle')}
          </p>
        </div>
        {total !== undefined ? <p className="text-muted-foreground shrink-0 text-sm">{tProduct('resultsCount', { count: total })}</p> : null}
      </header>
    );
  }
  return <CatalogListingResults categorySlug={category} header={renderHeader} />;
}
