import type { VestPattern } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';

/**
 * Cloth textures for the 3D jacket, computed as raw RGBA pixels so they need no canvas, no image file
 * and no network, and can be unit-tested. The viewer wraps them in three.js `DataTexture`s.
 *
 * Every mesh of the jacket carries UVs in scene units (see `vestGeometry`), so one repeat value per map
 * gives the same stripe width on the body, the sleeves and the lapels.
 */

/** Pixels per side of the colour tile (stripes, checks). */
export const CLOTH_TILE_PX = 128;
/** Scene units one colour tile covers: about 6 cm on a jacket about 75 cm long. */
export const CLOTH_TILE_UNITS = 0.14;

/** Pixels per side of the weave tile (the normal map). */
export const WEAVE_TILE_PX = 64;
/** Scene units one weave tile covers: fine enough to read as cloth, not as ridges. */
export const WEAVE_TILE_UNITS = 0.025;

type Rgb = readonly [number, number, number];

export function hexToRgb(hex: string): Rgb {
  const value = Number.parseInt(hex.replace('#', ''), 16);
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255];
}

function mix(color: Rgb, target: number, amount: number): Rgb {
  return [color[0] + (target - color[0]) * amount, color[1] + (target - color[1]) * amount, color[2] + (target - color[2]) * amount];
}

/** Deterministic 0–1 noise per pixel, so the same design always draws the same texture. */
function hash(x: number, y: number): number {
  const seed = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
  return seed - Math.floor(seed);
}

/** Light threads read on dark cloth and dark threads on light cloth. */
function threadTarget(color: Rgb): number {
  const luminance = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
  return luminance < 140 ? 255 : 0;
}

/** Coverage (0–1) of a line of `width` px centred every `period` px, anti-aliased over one pixel. */
function lineCoverage(position: number, period: number, width: number): number {
  const offset = Math.abs((((position % period) + period) % period) - period / 2);
  const edge = period / 2 - width / 2;
  return Math.min(Math.max(offset - edge + 0.5, 0), 1);
}

/**
 * Glen check (caro Prince of Wales): each half of the tile is either a small houndstooth-like check or
 * fine stripes, along both axes, with a light over-check line once per tile.
 */
function glenCheckAmount(x: number, y: number): number {
  const half = CLOTH_TILE_PX / 2;
  const isCheckColumn = x % half < half / 2;
  const isCheckRow = y % half < half / 2;
  const fineCheck = (Math.floor(x / 4) + Math.floor(y / 4)) % 2;
  const stripeX = x % 4 < 2 ? 1 : 0;
  const stripeY = y % 4 < 2 ? 1 : 0;
  const block = isCheckColumn === isCheckRow ? fineCheck : isCheckColumn ? stripeY : stripeX;
  const overCheck = Math.max(lineCoverage(x + half / 2, CLOTH_TILE_PX, 1.5), lineCoverage(y + half / 2, CLOTH_TILE_PX, 1.5));
  return Math.max(block * 0.11, overCheck * 0.3);
}

/** Tweed: mottled two-scale noise with scattered light flecks (neps). */
function tweedAmount(x: number, y: number): number {
  const coarse = hash(Math.floor(x / 6), Math.floor(y / 3));
  const fine = hash(x, y);
  const fleck = fine > 0.965 ? 0.5 : 0;
  return Math.max(coarse * 0.16 + fine * 0.08, fleck);
}

function patternAmount(pattern: VestPattern, x: number, y: number): number {
  switch (pattern) {
    case 'plain':
      return 0;
    case 'pinstripe':
      // Bốn sọc chỉ mỗi ô, khoảng 1,5 cm một sọc.
      return lineCoverage(x, CLOTH_TILE_PX / 4, 1.4) * 0.5;
    case 'windowpane':
      return Math.max(lineCoverage(x, CLOTH_TILE_PX, 2), lineCoverage(y, CLOTH_TILE_PX, 2)) * 0.38;
    case 'herringbone': {
      // Các dải chéo đổi hướng mỗi 16 px, chỉ đổi sáng tối nhẹ như vải xương cá.
      const direction = Math.floor(x / 16) % 2 === 0 ? 1 : -1;
      return (Math.sin(((x + direction * y) * Math.PI) / 4) * 0.5 + 0.5) * 0.12;
    }
    case 'glen-check':
      return glenCheckAmount(x, y);
    case 'tweed':
      return tweedAmount(x, y);
  }
}

/** RGBA pixels of the colour map: the cloth colour with the pattern woven in (sRGB). */
export function clothPixels(clothHex: string, pattern: VestPattern): Uint8Array {
  const size = CLOTH_TILE_PX;
  const base = hexToRgb(clothHex);
  const target = threadTarget(base);
  const pixels = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const grain = (hash(x, y) - 0.5) * 0.035;
      const [r, g, b] = mix(mix(base, target, patternAmount(pattern, x, y)), grain > 0 ? 255 : 0, Math.abs(grain));
      const offset = (y * size + x) * 4;
      pixels[offset] = Math.round(r);
      pixels[offset + 1] = Math.round(g);
      pixels[offset + 2] = Math.round(b);
      pixels[offset + 3] = 255;
    }
  }
  return pixels;
}

/** Thread height at a weave pixel: diagonal twill ribs, or ribs that zigzag for herringbone. */
function weaveHeight(pattern: VestPattern, x: number, y: number): number {
  // Tweed là sợi thô: mặt vải gồ ghề ngẫu nhiên thay vì gân chéo đều.
  if (pattern === 'tweed') return hash(Math.floor(x / 2), Math.floor(y / 2)) * 0.7 + Math.sin(((x + y) * Math.PI * 2) / 8) * 0.15 + 0.15;
  const band = Math.floor(x / 16) % 2 === 0 ? 1 : -1;
  const direction = pattern === 'herringbone' ? band : 1;
  return Math.sin(((x + direction * y) * Math.PI * 2) / 8) * 0.5 + 0.5;
}

/** RGBA pixels of the tangent-space normal map for the weave; wraps seamlessly at the tile edges. */
export function weaveNormalPixels(pattern: VestPattern, strength = 1.6): Uint8Array {
  const size = WEAVE_TILE_PX;
  const pixels = new Uint8Array(size * size * 4);
  const at = (x: number, y: number): number => weaveHeight(pattern, (x + size) % size, (y + size) % size);
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const dx = (at(x + 1, y) - at(x - 1, y)) * strength;
      const dy = (at(x, y + 1) - at(x, y - 1)) * strength;
      const length = Math.hypot(dx, dy, 1);
      const offset = (y * size + x) * 4;
      pixels[offset] = Math.round(((-dx / length) * 0.5 + 0.5) * 255);
      pixels[offset + 1] = Math.round(((-dy / length) * 0.5 + 0.5) * 255);
      pixels[offset + 2] = Math.round(((1 / length) * 0.5 + 0.5) * 255);
      pixels[offset + 3] = 255;
    }
  }
  return pixels;
}
