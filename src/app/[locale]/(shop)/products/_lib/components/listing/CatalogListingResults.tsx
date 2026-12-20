'use client';

import { usePathname, useRouter, useSearchParams } from 'next/navigation';

import { useTranslations } from 'next-intl';
import type { ReactNode } from 'react';

import { CatalogProductGrid } from '@/app/[locale]/(shop)/products/_lib/components/listing/CatalogProductGrid';
import { CatalogGridSkeleton } from '@/app/[locale]/(shop)/products/_lib/components/shared/ProductSkeletons';
import { useCatalogListing } from '@/app/[locale]/(shop)/products/_lib/hooks/useCatalogListing';
import { hasActiveFilters } from '@/app/[locale]/(shop)/products/_lib/utils/catalogUrlState';
import { Button } from '@/shared/components/Button';
import { Pagination } from '@/shared/components/Pagination';
import { QueryState } from '@/shared/components/QueryState';
import { cn } from '@/shared/styles/cn';

interface CatalogListingResultsProps {
  readonly categorySlug?: string;
  readonly header?: (total: number | undefined) => ReactNode;
}

export function CatalogListingResults({ categorySlug, header }: CatalogListingResultsProps): React.JSX.Element {
  const t = useTranslations('common');
  const tProduct = useTranslations('product');
  const { data, isLoading, isPlaceholderData, error, refetch, onPageChange } = useCatalogListing(categorySlug);
  const router = useRouter();
  const pathname = usePathname();
  const searchParams = useSearchParams();

  return (
    <div className="flex flex-col gap-8">
      {header?.(data?.meta.total)}

      <QueryState
        isLoading={isLoading}
        error={error}
        onRetry={refetch}
        loadingFallback={<CatalogGridSkeleton />}
        loadingLabel={t('loading')}
        errorTitle={tProduct('loadError')}
        errorDescription={t('errorDescription')}
        errorFallbackDescription={t('errorDescription')}
        retryLabel={t('retry')}
      >
        {data !== undefined ? (
          <>
            {/* The outgoing page recedes instead of disappearing — continuous feedback, not a gap. */}
            <div
              aria-busy={isPlaceholderData}
              className={cn('transition-opacity duration-(--duration-normal) ease-out', isPlaceholderData && 'pointer-events-none opacity-55')}
            >
              <CatalogProductGrid
                products={data.data}
                emptyStateAction={
                  hasActiveFilters(searchParams) ? (
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      onClick={() => {
                        router.push(pathname);
                      }}
                      className="cursor-pointer"
                    >
                      {tProduct('clearFilters')}
                    </Button>
                  ) : null
                }
              />
            </div>
            <span role="status" aria-live="polite" className="sr-only">
              {isPlaceholderData ? tProduct('loadingProducts') : ''}
            </span>
            {data.meta.totalPages > 1 && (
              <Pagination
                currentPage={data.meta.page}
                totalPages={data.meta.totalPages}
                onPageChange={onPageChange}
                previousLabel={tProduct('previousPage')}
                nextLabel={tProduct('nextPage')}
                navigationLabel={tProduct('pagination')}
              />
            )}
          </>
        ) : null}
      </QueryState>
    </div>
  );
}
