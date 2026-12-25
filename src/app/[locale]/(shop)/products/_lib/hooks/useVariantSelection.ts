'use client';

import { useState } from 'react';

import type { ColorOption, ProductDetail, ProductVariant, SizeOption } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';

const PLACEHOLDER_IMAGE = '/images/products/placeholder.jpg';

/** One gallery frame. `alt` is the API's alt text; `null` lets the gallery build one from the name. */
export interface GalleryImage {
  readonly url: string;
  readonly alt: string | null;
}

/**
 * What the price block shows. `regularPrice` is set only when the Backend reports a Sale Price below it
 * (BR-PRC-03) for one known price, never for a "from" range, so a strike-through is never guessed.
 */
export interface PriceView {
  readonly price: number;
  readonly regularPrice: number | null;
  readonly isFrom: boolean;
}

/**
 * The Variant axes the Shopper has to choose: an axis with one value is pre-selected, so it is never
 * asked for. Copy such as "Choose a size" names exactly these.
 */
export type PickableAxes = 'both' | 'color' | 'size' | 'none';

function toPickableAxes(colorCount: number, sizeCount: number): PickableAxes {
  const pickColor = colorCount > 1;
  const pickSize = sizeCount > 1;
  if (pickColor && pickSize) return 'both';
  if (pickColor) return 'color';
  if (pickSize) return 'size';
  return 'none';
}

function distinctById<T extends { id: string }>(items: readonly T[]): T[] {
  const seen = new Set<string>();
  return items.filter((item) => {
    if (seen.has(item.id)) return false;
    seen.add(item.id);
    return true;
  });
}

function toPriceView(variant: ProductVariant | undefined, isFrom: boolean): PriceView {
  if (variant === undefined) return { price: 0, regularPrice: null, isFrom: false };
  const onSale = !isFrom && variant.regularPrice > variant.price;
  return { price: variant.price, regularPrice: onSale ? variant.regularPrice : null, isFrom };
}

/**
 * PDP Variant choice: every Variant is one size × one color (BR-CAT-02), so a Variant resolves once
 * both axes are picked. An axis with a single value is pre-selected. Images follow the chosen color
 * (BR-CAT-05): its own images with the shared ones (`colorId: null`), primary first. No chosen color,
 * or a color with neither, shows all of the Product's images. Sizes that have no Variant in the chosen
 * color are reported so the selector can disable them and say why.
 */
export function useVariantSelection(product: ProductDetail) {
  const colors: ColorOption[] = distinctById(product.variants.map((v) => v.color));
  const sizes: SizeOption[] = distinctById(product.variants.map((v) => v.size));
  const [colorCode, setColorCode] = useState<string | undefined>(colors.length === 1 ? colors[0]?.code : undefined);
  const [sizeCode, setSizeCode] = useState<string | undefined>(sizes.length === 1 ? sizes[0]?.code : undefined);

  const selectedColor = colors.find((c) => c.code === colorCode);
  const selectedSize = sizes.find((s) => s.code === sizeCode);
  const selectedVariant: ProductVariant | null = product.variants.find((v) => v.color.code === colorCode && v.size.code === sizeCode) ?? null;

  const variantsInColor = colorCode === undefined ? product.variants : product.variants.filter((v) => v.color.code === colorCode);
  const availableSizeCodes: ReadonlySet<string> = new Set(variantsInColor.map((v) => v.size.code));

  const colorImages =
    selectedColor === undefined ? [] : product.images.filter((image) => image.colorId === selectedColor.id || image.colorId === null);
  const shown = colorImages.length > 0 ? colorImages : product.images;
  const images: GalleryImage[] =
    shown.length > 0
      ? [...shown].sort((a, b) => Number(b.isPrimary) - Number(a.isPrimary)).map((image) => ({ url: image.url, alt: image.altText }))
      : [{ url: PLACEHOLDER_IMAGE, alt: null }];

  const prices = product.variants.map((v) => v.price);
  const minPrice = prices.length > 0 ? Math.min(...prices) : 0;
  const isRange = prices.some((p) => p !== minPrice);
  const cheapest = product.variants.find((v) => v.price === minPrice);
  const priceView = selectedVariant === null ? toPriceView(cheapest, isRange) : toPriceView(selectedVariant, false);

  /** Picking a color keeps the size only when that pair exists; otherwise the size is cleared. */
  const selectColor = (code: string): void => {
    setColorCode(code);
    if (sizeCode !== undefined && !product.variants.some((v) => v.color.code === code && v.size.code === sizeCode)) {
      setSizeCode(sizes.length === 1 ? sizes[0]?.code : undefined);
    }
  };

  return {
    colors,
    sizes,
    pickableAxes: toPickableAxes(colors.length, sizes.length),
    colorCode,
    sizeCode,
    selectedColor,
    selectedSize,
    selectedVariant,
    availableSizeCodes,
    images,
    minPrice,
    isRange,
    priceView,
    /** Both axes that exist have a value, i.e. the Shopper has nothing left to pick. */
    isComplete: selectedVariant !== null,
    selectColor,
    selectSize: setSizeCode,
  };
}

export type VariantSelectionState = ReturnType<typeof useVariantSelection>;
