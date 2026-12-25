'use client';

import { Share2, ShoppingBag } from 'lucide-react';
import { useTranslations } from 'next-intl';

import { VariantSelector } from '@/app/[locale]/(shop)/products/_lib/components/detail/VariantSelector';
import type { VariantSelectionState } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';
import { shareProductLink } from '@/app/[locale]/(shop)/products/_lib/utils/shareProductLink';
import { Button } from '@/shared/components/Button';
import { notify } from '@/shared/utils/notification';

type AddToCartSectionProps = Pick<
  VariantSelectionState,
  'colors' | 'sizes' | 'pickableAxes' | 'selectedColor' | 'selectedSize' | 'availableSizeCodes' | 'selectColor' | 'selectSize'
> & {
  readonly productName: string;
};

const ORDERING_NOTE_ID = 'product-ordering-note';

/**
 * Variant picker plus the buy action. Ordering opens with ticket 51 (server Cart); until then the
 * button stays disabled and the reason is linked to it, instead of adding to a Cart that cannot be
 * checked out.
 */
export function AddToCartSection({
  productName,
  colors,
  sizes,
  pickableAxes,
  selectedColor,
  selectedSize,
  availableSizeCodes,
  selectColor,
  selectSize,
}: AddToCartSectionProps): React.JSX.Element {
  const t = useTranslations('product.detail');

  const handleShare = (): void => {
    shareProductLink(productName)
      .then((outcome) => {
        if (outcome === 'copied') notify.success(t('linkCopied'));
      })
      .catch(() => {
        notify.error(t('shareFailed'));
      });
  };

  return (
    <div className="space-y-6">
      <VariantSelector
        colors={colors}
        sizes={sizes}
        selectedColor={selectedColor}
        selectedSize={selectedSize}
        availableSizeCodes={availableSizeCodes}
        onSelectColor={selectColor}
        onSelectSize={selectSize}
      />

      <div className="space-y-3">
        <div className="flex gap-3">
          <Button
            variant="default"
            size="lg"
            className="h-12 flex-1 text-base font-semibold"
            disabled
            aria-describedby={ORDERING_NOTE_ID}
            data-testid="add-to-cart"
          >
            <ShoppingBag aria-hidden="true" className="size-5" />
            {t('comingSoon')}
          </Button>
          <Button type="button" variant="outline" size="lg" className="size-12 shrink-0 p-0" onClick={handleShare} aria-label={t('share')}>
            <Share2 aria-hidden="true" className="size-5" />
          </Button>
        </div>
        <p id={ORDERING_NOTE_ID} className="text-muted-foreground text-sm leading-6">
          {t('orderingNotOpen', { axes: pickableAxes })}
        </p>
      </div>
    </div>
  );
}
