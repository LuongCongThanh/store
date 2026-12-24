// Hallmark redesign · design-system: DESIGN.md · scope: app page (functional, no enrichment)
'use client';

import { Fragment } from 'react';

import { ChevronRight } from 'lucide-react';
import { useTranslations } from 'next-intl';

import type { CategoryEntry } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import { CatalogListingResults } from '@/app/[locale]/(shop)/products/_lib/components/listing/CatalogListingResults';
import { FilterSidebar } from '@/app/[locale]/(shop)/products/_lib/components/listing/FilterSidebar';
import { useCategoryTree } from '@/app/[locale]/(shop)/products/_lib/queries/useCategoryTree';
import { getCategoryTrail } from '@/app/[locale]/(shop)/products/_lib/utils/categoryTree';
import { PageShell } from '@/shared/components/PageShell';
import { QueryState } from '@/shared/components/QueryState';

interface CategoryPageClientProps {
  readonly slug: string;
}

/** Client-driven (Decision #87); the Category tree and products come from the API. */
export function CategoryPageClient({ slug }: CategoryPageClientProps): React.JSX.Element {
  const t = useTranslations('common');
  const { data: categories, isLoading, error, refetch } = useCategoryTree();

  return (
    <PageShell.Browse>
      <QueryState
        isLoading={isLoading}
        error={error}
        onRetry={refetch}
        loadingLabel={t('loading')}
        errorTitle={t('errorTitle')}
        errorFallbackDescription={t('errorDescription')}
        retryLabel={t('retry')}
      >
        <CategoryPageContent slug={slug} categories={categories?.flat ?? []} />
      </QueryState>
    </PageShell.Browse>
  );
}

function CategoryPageContent({ slug, categories }: { readonly slug: string; readonly categories: readonly CategoryEntry[] }): React.JSX.Element {
  const t = useTranslations('product');
  const trail = getCategoryTrail(categories, slug);
  const category = trail.at(-1);

  if (category === undefined) {
    return (
      <div className="flex min-h-100 flex-col items-center justify-center text-center">
        <h1 className="text-2xl font-bold">{t('categoryPage.notFoundTitle')}</h1>
        <p className="text-muted-foreground mt-2">{t('categoryPage.notFoundDescription')}</p>
      </div>
    );
  }

  return (
    <>
      <nav aria-label={t('categoryPage.breadcrumbLabel')} className="text-muted-foreground mb-8 flex items-center gap-1.5 text-sm">
        <span>{t('categoryPage.home')}</span>
        <ChevronRight className="size-3.5" />
        <span>{t('categories')}</span>
        {trail.slice(0, -1).map((ancestor) => (
          <Fragment key={ancestor.id}>
            <ChevronRight className="size-3.5" />
            <span>{ancestor.name}</span>
          </Fragment>
        ))}
        <ChevronRight className="size-3.5" />
        <span className="text-foreground line-clamp-1 font-medium">{category.name}</span>
      </nav>

      <header className="mb-10">
        <h1 className="text-3xl font-bold tracking-tight text-balance sm:text-4xl">{category.name}</h1>
      </header>

      <div className="flex flex-col gap-8 lg:flex-row lg:gap-10">
        {/* Sidebar */}
        <div className="w-full lg:w-64 lg:shrink-0">
          <FilterSidebar activeCategorySlug={slug} />
        </div>

        {/* Content */}
        <div className="flex-1">
          <CatalogListingResults categorySlug={slug} />
        </div>
      </div>
    </>
  );
}
