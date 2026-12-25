// Hallmark redesign · design-system: DESIGN.md · scope: app page (functional, no enrichment)
// Apple Design pass · §1 Response — a skeleton shaped like the real layout, so first paint never
// jumps. A centred spinner tells the user "wait"; a skeleton tells them what is arriving and where.
import { Skeleton } from '@/shared/components/Skeleton';

const GRID_PLACEHOLDER_COUNT = 12;

/** PLP / related-products grid placeholder — same columns and card proportions as `CatalogProductGrid`. */
export function CatalogGridSkeleton({ count = GRID_PLACEHOLDER_COUNT }: { readonly count?: number }): React.JSX.Element {
  return (
    <div className="grid grid-cols-2 gap-x-4 gap-y-8 sm:grid-cols-3 lg:grid-cols-4 lg:gap-x-6" aria-hidden="true">
      {Array.from({ length: count }).map((_, i) => (
        <div key={`product-skeleton-${i.toString()}`} className="bg-card overflow-hidden rounded-xl border shadow-sm">
          <Skeleton className="aspect-[4/5] w-full rounded-none" />
          <div className="flex flex-col gap-2 p-4">
            <Skeleton className="h-4 w-full" />
            <Skeleton className="h-4 w-2/3" />
            <Skeleton className="mt-1 h-5 w-24" />
          </div>
        </div>
      ))}
    </div>
  );
}

/** PDP placeholder — mirrors the 7/5 gallery / decision split so the real content lands in place. */
export function ProductDetailSkeleton(): React.JSX.Element {
  return (
    <div aria-hidden="true">
      <Skeleton className="mb-4 h-4 w-56 sm:mb-8" />
      <div className="grid grid-cols-1 gap-8 lg:grid-cols-12 lg:gap-x-12">
        <div className="flex flex-col gap-3 lg:col-span-7 lg:flex-row-reverse lg:gap-4">
          <Skeleton className="aspect-[4/5] w-full rounded-none max-sm:-mx-4 max-sm:w-[calc(100%+2rem)] sm:rounded-xl lg:flex-1" />
          <div className="flex gap-3 max-sm:hidden lg:w-20 lg:flex-col">
            {Array.from({ length: 4 }).map((_, i) => (
              <Skeleton key={`thumb-skeleton-${i.toString()}`} className="aspect-[4/5] w-20 shrink-0 rounded-lg" />
            ))}
          </div>
        </div>

        <div className="flex flex-col gap-6 lg:col-span-5">
          <div className="space-y-3">
            <Skeleton className="h-9 w-4/5" />
            <Skeleton className="h-9 w-40" />
          </div>
          <div className="space-y-3 border-t pt-6">
            <Skeleton className="h-4 w-24" />
            <div className="flex gap-3">
              {Array.from({ length: 4 }).map((_, i) => (
                <Skeleton key={`color-skeleton-${i.toString()}`} className="size-11 rounded-full" />
              ))}
            </div>
          </div>
          <div className="space-y-3">
            <Skeleton className="h-4 w-24" />
            <div className="flex gap-2">
              {Array.from({ length: 5 }).map((_, i) => (
                <Skeleton key={`size-skeleton-${i.toString()}`} className="h-11 w-14 rounded-lg" />
              ))}
            </div>
          </div>
          <Skeleton className="h-12 w-full rounded-lg" />
        </div>
      </div>
    </div>
  );
}
