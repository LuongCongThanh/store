import { describe, expect, it } from 'vitest';

import {
  CLOTH_TILE_PX,
  clothPixels,
  hexToRgb,
  WEAVE_TILE_PX,
  weaveNormalPixels,
} from '@/app/[locale]/(shop)/products/_lib/components/detail/fabricTexture';
import { VEST_PATTERNS } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';

function brightestRed(pixels: Uint8Array): number {
  let brightest = 0;
  for (let offset = 0; offset < pixels.length; offset += 4) brightest = Math.max(brightest, pixels[offset] ?? 0);
  return brightest;
}

describe('clothPixels', () => {
  it.each(VEST_PATTERNS)('fills a whole opaque tile for %s', (pattern) => {
    const pixels = clothPixels('#243247', pattern);

    expect(pixels).toHaveLength(CLOTH_TILE_PX * CLOTH_TILE_PX * 4);
    expect(pixels.filter((_value, index) => index % 4 === 3).every((alpha) => alpha === 255)).toBe(true);
  });

  it('stays close to the cloth colour when plain', () => {
    const [red] = hexToRgb('#243247');

    expect(Math.abs(brightestRed(clothPixels('#243247', 'plain')) - red)).toBeLessThanOrEqual(10);
  });

  it('weaves light threads into dark cloth for a pinstripe', () => {
    const [red] = hexToRgb('#1E1E21');

    expect(brightestRed(clothPixels('#1E1E21', 'pinstripe'))).toBeGreaterThan(red + 60);
  });

  it('draws the same texture every time', () => {
    expect(clothPixels('#C4AF91', 'windowpane')).toEqual(clothPixels('#C4AF91', 'windowpane'));
  });
});

describe('weaveNormalPixels', () => {
  it('encodes normals that face out of the surface', () => {
    const pixels = weaveNormalPixels('plain');

    expect(pixels).toHaveLength(WEAVE_TILE_PX * WEAVE_TILE_PX * 4);
    // Kênh xanh dương (z) luôn trên 128: pháp tuyến hướng ra ngoài, không lật mặt.
    expect(pixels.filter((_value, index) => index % 4 === 2).every((blue) => blue > 128)).toBe(true);
  });

  it('tiles without a seam: the first and last columns continue the same ribs', () => {
    const pixels = weaveNormalPixels('plain');
    const red = (x: number, y: number): number => pixels[(y * WEAVE_TILE_PX + x) * 4] ?? 0;

    // Gân chéo chu kỳ 8 px chia hết 64: cột cuối (tính đạo hàm qua mép, sang cột 0) phải giống cột cách nó 8 px.
    expect(red(WEAVE_TILE_PX - 1, 5)).toBe(red(WEAVE_TILE_PX - 9, 5));
    expect(red(0, 5)).toBe(red(8, 5));
  });
});
