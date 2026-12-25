'use client';

import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { useLocale, useTranslations } from 'next-intl';

import type { PriceView } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';
import { calculateDiscountPercent } from '@/app/[locale]/(shop)/products/_lib/utils/discount';
import { cn } from '@/shared/styles/cn';
import { SPRING_UI } from '@/shared/styles/motion';
import { formatCurrency } from '@/shared/utils/currency';

interface ProductPriceProps {
  readonly view: PriceView;
  readonly size: 'lg' | 'sm';
}

/**
 * The PDP price. Brand red is reserved for the price itself (DESIGN.md); the regular price and the
 * discount only appear when the Backend reports a Sale Price for this exact price. Resolving a SKU is
 * a real state change, so the number moves rather than blinking (reduced motion: a short fade).
 */
export function ProductPrice({ view, size }: ProductPriceProps): React.JSX.Element {
  const t = useTranslations('product');
  const locale = useLocale();
  const prefersReducedMotion = useReducedMotion() ?? false;
  const isLarge = size === 'lg';

  return (
    <div className={cn('flex flex-wrap items-baseline gap-x-3 gap-y-1', isLarge ? 'min-h-9' : 'min-h-7')}>
      <span className="relative inline-flex overflow-hidden">
        <AnimatePresence mode="popLayout" initial={false}>
          <motion.span
            key={`${String(view.price)}-${String(view.isFrom)}`}
            initial={prefersReducedMotion ? { opacity: 0 } : { y: 14, opacity: 0 }}
            animate={prefersReducedMotion ? { opacity: 1 } : { y: 0, opacity: 1 }}
            exit={prefersReducedMotion ? { opacity: 0 } : { y: -14, opacity: 0 }}
            transition={prefersReducedMotion ? { duration: 0.15, ease: 'easeOut' } : SPRING_UI}
            className={cn('text-brand-600 font-bold tracking-tight tabular-nums', isLarge ? 'text-3xl' : 'text-lg')}
          >
            {view.isFrom ? (
              <span className={cn('text-muted-foreground mr-1.5 font-normal', isLarge ? 'text-base' : 'text-xs')}>{t('fromPrice')}</span>
            ) : null}
            {formatCurrency(view.price, locale)}
          </motion.span>
        </AnimatePresence>
      </span>
      {view.regularPrice === null ? null : (
        <>
          <span className={cn('text-muted-foreground tabular-nums line-through', isLarge ? 'text-base' : 'text-xs')}>
            <span className="sr-only">{t('detail.regularPrice')} </span>
            {formatCurrency(view.regularPrice, locale)}
          </span>
          {isLarge ? (
            <span className="bg-brand-50 text-brand-700 rounded-full px-2.5 py-0.5 text-xs font-semibold">
              {t('detail.discount', { percent: calculateDiscountPercent(view.regularPrice, view.price) })}
            </span>
          ) : null}
        </>
      )}
    </div>
  );
}
