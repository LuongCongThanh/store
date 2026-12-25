'use client';

import { motion, useReducedMotion } from 'framer-motion';
import { useTranslations } from 'next-intl';

import type { ColorOption, SizeOption } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import { cn } from '@/shared/styles/cn';
import { SPRING_UI } from '@/shared/styles/motion';

interface VariantSelectorProps {
  readonly colors: readonly ColorOption[];
  readonly sizes: readonly SizeOption[];
  readonly selectedColor: ColorOption | undefined;
  readonly selectedSize: SizeOption | undefined;
  /** Sizes that have a Variant in the selected color; every size when no color is picked. */
  readonly availableSizeCodes: ReadonlySet<string>;
  readonly onSelectColor: (code: string) => void;
  readonly onSelectSize: (code: string) => void;
}

/** Element id the mobile bar scrolls to when the Shopper still has an axis to pick. */
export const VARIANT_SELECTOR_ID = 'product-variant-selector';

function AxisLegend({ title, value }: { readonly title: string; readonly value: string | undefined }): React.JSX.Element {
  return (
    <legend className="mb-3 flex w-full items-baseline justify-between gap-3 text-sm">
      <span className="text-muted-foreground font-semibold">{title}</span>
      {value === undefined ? null : <span className="text-foreground font-semibold">{value}</span>}
    </legend>
  );
}

/** The two Variant axes, color and size (BR-CAT-02). */
export function VariantSelector({
  colors,
  sizes,
  selectedColor,
  selectedSize,
  availableSizeCodes,
  onSelectColor,
  onSelectSize,
}: VariantSelectorProps): React.JSX.Element | null {
  const t = useTranslations('product');
  const prefersReducedMotion = useReducedMotion() ?? false;
  const ringTransition = prefersReducedMotion ? { duration: 0 } : SPRING_UI;

  if (colors.length === 0 && sizes.length === 0) return null;

  const hasUnavailableSize = selectedColor !== undefined && sizes.some((size) => !availableSizeCodes.has(size.code));

  return (
    <div id={VARIANT_SELECTOR_ID} className="scroll-mt-28 space-y-6">
      {colors.length > 0 ? (
        <fieldset>
          <AxisLegend title={t('color')} value={selectedColor?.name} />
          <div className="flex flex-wrap gap-3">
            {colors.map((color) => {
              const isSelected = selectedColor?.code === color.code;
              return (
                <motion.button
                  key={color.code}
                  type="button"
                  onClick={() => {
                    onSelectColor(color.code);
                  }}
                  whileTap={{ scale: 0.94 }}
                  transition={SPRING_UI}
                  aria-pressed={isSelected}
                  aria-label={t('detail.colorSwatch', { name: color.name })}
                  title={color.name}
                  className="focus-visible:ring-ring relative flex size-11 items-center justify-center rounded-full focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
                >
                  {isSelected ? (
                    <motion.span
                      layoutId="variant-color-ring"
                      transition={ringTransition}
                      className="border-foreground pointer-events-none absolute inset-0 rounded-full border-2"
                    />
                  ) : null}
                  {/* Viền mảnh giữ swatch trắng/kem nhìn thấy được trên nền paper. */}
                  <span className="border-border size-8 rounded-full border" style={{ backgroundColor: color.hex }} aria-hidden="true" />
                </motion.button>
              );
            })}
          </div>
        </fieldset>
      ) : null}

      {sizes.length > 0 ? (
        <fieldset>
          <AxisLegend title={t('size')} value={selectedSize?.name} />
          <div className="flex flex-wrap gap-2">
            {sizes.map((size) => {
              const isSelected = selectedSize?.code === size.code;
              const isAvailable = availableSizeCodes.has(size.code);
              return (
                <motion.button
                  key={size.code}
                  type="button"
                  onClick={() => {
                    onSelectSize(size.code);
                  }}
                  disabled={!isAvailable}
                  whileTap={isAvailable ? { scale: 0.95 } : undefined}
                  transition={SPRING_UI}
                  aria-pressed={isSelected}
                  aria-label={
                    isAvailable || selectedColor === undefined
                      ? undefined
                      : t('detail.sizeUnavailable', { size: size.name, color: selectedColor.name })
                  }
                  className={cn(
                    'focus-visible:ring-ring relative flex min-h-11 min-w-14 items-center justify-center rounded-lg border px-4 text-sm font-medium uppercase transition-colors duration-150 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none',
                    isSelected && 'border-transparent',
                    !isSelected && isAvailable && 'hover:border-foreground active:bg-muted',
                    !isAvailable && 'text-muted-foreground bg-muted/50 cursor-not-allowed line-through',
                  )}
                >
                  {isSelected ? (
                    <motion.span
                      layoutId="variant-size-ring"
                      transition={ringTransition}
                      className="border-foreground pointer-events-none absolute inset-0 rounded-lg border-2"
                    />
                  ) : null}
                  <span className="relative">{size.name}</span>
                </motion.button>
              );
            })}
          </div>
          {hasUnavailableSize ? (
            <p className="text-muted-foreground mt-2 text-xs">{t('detail.someSizesUnavailable', { color: selectedColor.name })}</p>
          ) : null}
        </fieldset>
      ) : null}
    </div>
  );
}
