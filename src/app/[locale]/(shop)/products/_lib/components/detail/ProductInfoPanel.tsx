'use client';

import { useRef } from 'react';

import { useTranslations } from 'next-intl';

import type { ProductDetail } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import { AddToCartSection } from '@/app/[locale]/(shop)/products/_lib/components/detail/AddToCartSection';
import { MobileBuyBar } from '@/app/[locale]/(shop)/products/_lib/components/detail/MobileBuyBar';
import { ProductPrice } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductPrice';
import type { VariantSelectionState } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';

interface ProductInfoPanelProps {
  readonly product: ProductDetail;
  readonly selection: VariantSelectionState;
}

/**
 * Name, price, Variant choice and the buy action — the decision column. It stays in view on desktop
 * while the gallery scrolls; it holds nothing tall (no description, no 3D) so the sticky pane always
 * fits the viewport. Shipping, return and warranty claims are not shown: no verified source yet.
 */
export function ProductInfoPanel({ product, selection }: ProductInfoPanelProps): React.JSX.Element {
  const t = useTranslations('product.detail');
  const buyBlockRef = useRef<HTMLDivElement>(null);
  const { priceView, isComplete, pickableAxes } = selection;

  return (
    <div className="flex flex-col gap-6 lg:sticky lg:top-24 lg:self-start">
      <div className="space-y-3">
        <h1 className="text-2xl leading-tight font-bold tracking-tight text-balance wrap-anywhere sm:text-3xl lg:text-4xl">{product.name}</h1>
        <div>
          <ProductPrice view={priceView} size="lg" />
          {priceView.isFrom ? <p className="text-muted-foreground mt-1.5 text-sm">{t('pickForExactPrice', { axes: pickableAxes })}</p> : null}
        </div>
      </div>

      <div ref={buyBlockRef} className="border-t pt-6">
        <AddToCartSection productName={product.name} {...selection} />
      </div>

      <MobileBuyBar productName={product.name} priceView={priceView} isComplete={isComplete} pickableAxes={pickableAxes} anchorRef={buyBlockRef} />
    </div>
  );
}
