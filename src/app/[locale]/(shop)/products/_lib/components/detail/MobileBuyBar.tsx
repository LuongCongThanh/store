'use client';

import { useEffect, useRef, useState } from 'react';

import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { useTranslations } from 'next-intl';

import { ProductPrice } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductPrice';
import { VARIANT_SELECTOR_ID } from '@/app/[locale]/(shop)/products/_lib/components/detail/VariantSelector';
import type { PickableAxes, PriceView } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';
import { Button } from '@/shared/components/Button';
import { SPRING_SHEET } from '@/shared/styles/motion';

interface MobileBuyBarProps {
  readonly productName: string;
  readonly priceView: PriceView;
  /** Every Variant axis has a value. */
  readonly isComplete: boolean;
  /** The axes the CTA names, e.g. "Choose a size". */
  readonly pickableAxes: PickableAxes;
  /** The in-flow buy block. The bar only exists while that block is off-screen — never both at once. */
  readonly anchorRef: React.RefObject<HTMLDivElement | null>;
}

/** Moves the reader back to the selector and puts focus on its first control, for keyboard and SR users. */
function revealVariantSelector(prefersReducedMotion: boolean): void {
  const selector = document.getElementById(VARIANT_SELECTOR_ID);
  if (selector === null) return;
  selector.scrollIntoView({ behavior: prefersReducedMotion ? 'auto' : 'smooth', block: 'start' });
  selector.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus({ preventScroll: true });
}

/**
 * On a phone the buy block sits below the fold once the reader scrolls the gallery and description.
 * The bar re-offers the price and the one useful next step: picking the Variant while one is missing.
 * Once the Variant resolves there is nothing to do here until ordering opens (ticket 51), so the bar
 * stays away instead of pinning a disabled button over the page.
 */
export function MobileBuyBar({ productName, priceView, isComplete, pickableAxes, anchorRef }: MobileBuyBarProps): React.JSX.Element {
  const t = useTranslations('product.detail');
  const prefersReducedMotion = useReducedMotion() ?? false;
  const [isAnchorVisible, setIsAnchorVisible] = useState(true);
  // Chỉ bật thanh sau khi khối mua đã từng được thấy, để nó không loé lên ở lần paint đầu.
  const hasSeenAnchor = useRef(false);

  useEffect(() => {
    const anchor = anchorRef.current;
    if (anchor === null) return;

    const observer = new IntersectionObserver(
      (entries) => {
        const entry = entries[0];
        if (entry === undefined) return;
        if (entry.isIntersecting) hasSeenAnchor.current = true;
        setIsAnchorVisible(entry.isIntersecting || !hasSeenAnchor.current);
      },
      { rootMargin: '-72px 0px -96px 0px' },
    );

    observer.observe(anchor);
    return () => {
      observer.disconnect();
    };
  }, [anchorRef]);

  return (
    <AnimatePresence>
      {isAnchorVisible || isComplete ? null : (
        <motion.div
          initial={prefersReducedMotion ? { opacity: 0 } : { y: '100%', opacity: 0 }}
          animate={prefersReducedMotion ? { opacity: 1 } : { y: '0%', opacity: 1 }}
          exit={prefersReducedMotion ? { opacity: 0 } : { y: '100%', opacity: 0 }}
          transition={prefersReducedMotion ? { duration: 0.2, ease: 'easeOut' } : SPRING_SHEET}
          className="bg-background/90 supports-[backdrop-filter]:bg-background/75 fixed inset-x-0 bottom-0 z-(--z-index-drawer) border-t pb-[env(safe-area-inset-bottom)] backdrop-blur-xl backdrop-saturate-150 lg:hidden"
        >
          <div className="mx-auto flex max-w-7xl items-center gap-3 px-4 py-3">
            <div className="min-w-0 flex-1">
              <p className="text-muted-foreground line-clamp-1 text-xs font-medium">{productName}</p>
              <ProductPrice view={priceView} size="sm" />
            </div>

            <Button
              type="button"
              variant="default"
              size="lg"
              className="h-12 shrink-0 px-5 font-semibold"
              onClick={() => {
                revealVariantSelector(prefersReducedMotion);
              }}
            >
              {t('chooseOptions', { axes: pickableAxes })}
            </Button>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
