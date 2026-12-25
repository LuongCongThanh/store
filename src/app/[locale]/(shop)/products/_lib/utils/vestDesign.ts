import type { IllustrativeColorId } from '@/app/[locale]/(shop)/home/_lib/content/illustrative-colors';
import { ILLUSTRATIVE_COLORS } from '@/app/[locale]/(shop)/home/_lib/content/illustrative-colors';

/**
 * The jacket design a shopper previews on the PDP 3D model: lapel, lining, buttons, cloth pattern and a
 * monogram on the lining. It lives in the URL so a design can be shared as a link; the cloth colour is
 * not here because the selected Variant's Color already owns it. A preview only: nothing here is sent
 * with an order or changes a price (no tailoring option data exists yet).
 *
 * Colours are the illustrative ones (docs/canonical/business/product-3d-viewer.md#vải-và-màu-minh-họa),
 * not fabric codes.
 */

export const VEST_PATTERNS = ['plain', 'pinstripe', 'glen-check', 'windowpane', 'herringbone', 'tweed'] as const;
export type VestPattern = (typeof VEST_PATTERNS)[number];

export const VEST_BUTTONS = ['horn-dark', 'horn-brown', 'gilt', 'tonal'] as const;
export type VestButton = (typeof VEST_BUTTONS)[number];

export const VEST_COLOR_IDS: readonly IllustrativeColorId[] = ILLUSTRATIVE_COLORS.map((color) => color.id);

/**
 * Kiểu vest, Kiểu ve and Phom from docs/canonical/business/tailoring.md#kiểu-vest, with the codes the
 * asset brief uses in file names (docs/supporting/research/3d/vest-asset-brief.md). The shapes are drawn
 * by the illustrative model only; no tailor has confirmed them yet, so they are previews, not order options.
 */
export const VEST_STYLES = ['classic', 'italian', 'double-breasted', 'mandarin', 'long'] as const;
export type VestStyle = (typeof VEST_STYLES)[number];

/**
 * The Kiểu vest the web shows. tailoring.md#kiểu-vest: a style the shop's tailor has not confirmed
 * does not appear on the web. None is confirmed yet; the classic one stays because it is the 3D
 * designer's default. Add a style here once the tailor confirms it; the model already draws all five.
 */
export const OFFERED_VEST_STYLES: readonly VestStyle[] = ['classic'];

export const VEST_LAPEL_STYLES = ['notch', 'peak', 'shawl'] as const;
export type VestLapelStyle = (typeof VEST_LAPEL_STYLES)[number];

export const VEST_FITS = ['slim', 'regular', 'wide'] as const;
export type VestFit = (typeof VEST_FITS)[number];

/** A mandarin jacket has a standing collar and no lapels, so it has no Kiểu ve (tailoring.md). */
export function hasLapels(style: VestStyle): boolean {
  return style !== 'mandarin';
}

export type VestLapel = 'match' | IllustrativeColorId;

export interface VestDesign {
  readonly style: VestStyle;
  /** Ignored by a style without lapels; kept so switching back restores it. */
  readonly lapelStyle: VestLapelStyle;
  readonly fit: VestFit;
  /** `match` cuts the lapel from the body cloth; a colour gives a contrast lapel. */
  readonly lapel: VestLapel;
  readonly lining: IllustrativeColorId;
  readonly buttons: VestButton;
  readonly pattern: VestPattern;
  /** Already sanitised; empty for no monogram. */
  readonly monogram: string;
  /** Cut away the front of the jacket to show the lining and the monogram. */
  readonly interior: boolean;
  /** Dress the jacket with a shirt and tie; without them the V shows the inside of the jacket. */
  readonly shirt: boolean;
}

export const DEFAULT_VEST_DESIGN: VestDesign = {
  style: 'classic',
  lapelStyle: 'notch',
  fit: 'regular',
  lapel: 'match',
  lining: 'charcoal',
  buttons: 'horn-dark',
  pattern: 'plain',
  monogram: '',
  interior: false,
  shirt: false,
};

export const MONOGRAM_MAX_LENGTH = 12;

/** Search params the design owns; every other param on the URL is left alone. */
const PARAM = {
  style: 'style',
  lapelStyle: 'lapelStyle',
  fit: 'fit',
  lapel: 'lapel',
  lining: 'lining',
  buttons: 'buttons',
  pattern: 'pattern',
  monogram: 'monogram',
  interior: 'inside',
  shirt: 'shirt',
} as const;

function pick<T extends string>(options: readonly T[], value: string | null, fallback: T): T {
  return options.find((option) => option === value) ?? fallback;
}

/**
 * Slug of the "Bộ vest" Category in be-demo. The 3D jacket and its designer only illustrate a vest,
 * so a bag, shoe or shirt must not open on it. The Backend's `garmentType` would be the better
 * signal, but it is `null` on every Product and not yet in the generated contract.
 */
export const VEST_CATEGORY_SLUG = 'bo-vest';

/** The Product sits in the vest Category or below it, judged from its Category trail (root first). */
export function isVestCategoryTrail(trail: ReadonlyArray<{ readonly slug: string }>): boolean {
  return trail.some((category) => category.slug === VEST_CATEGORY_SLUG);
}

/**
 * Letters (any script, so Vietnamese diacritics work), digits, spaces and `. & ' -`; runs of spaces
 * collapse to one; at most `MONOGRAM_MAX_LENGTH` characters. Anything else is dropped, not rejected.
 */
export function sanitizeMonogram(raw: string): string {
  const allowed = raw.normalize('NFC').replace(/[^\p{L}\p{N} .&'-]/gu, '');
  // Đếm theo đơn vị UTF-16 như maxLength của ô nhập; chữ còn lại sau lọc đều nằm trong BMP.
  return allowed.replace(/ {2,}/g, ' ').trimStart().slice(0, MONOGRAM_MAX_LENGTH);
}

interface SearchParamsReader {
  get: (name: string) => string | null;
}

/** The design in a URL; unknown or missing values fall back to the default, never throw. */
export function parseVestDesign(params: SearchParamsReader): VestDesign {
  return {
    style: pick(OFFERED_VEST_STYLES, params.get(PARAM.style), DEFAULT_VEST_DESIGN.style),
    lapelStyle: pick(VEST_LAPEL_STYLES, params.get(PARAM.lapelStyle), DEFAULT_VEST_DESIGN.lapelStyle),
    fit: pick(VEST_FITS, params.get(PARAM.fit), DEFAULT_VEST_DESIGN.fit),
    lapel: pick<VestLapel>(['match', ...VEST_COLOR_IDS], params.get(PARAM.lapel), DEFAULT_VEST_DESIGN.lapel),
    lining: pick(VEST_COLOR_IDS, params.get(PARAM.lining), DEFAULT_VEST_DESIGN.lining),
    buttons: pick(VEST_BUTTONS, params.get(PARAM.buttons), DEFAULT_VEST_DESIGN.buttons),
    pattern: pick(VEST_PATTERNS, params.get(PARAM.pattern), DEFAULT_VEST_DESIGN.pattern),
    monogram: sanitizeMonogram(params.get(PARAM.monogram) ?? '').trim(),
    interior: params.get(PARAM.interior) === '1',
    shirt: params.get(PARAM.shirt) === '1',
  };
}

/**
 * A copy of `params` carrying `design`. Default values are removed rather than written, so an untouched
 * design leaves the URL as it was.
 */
export function withVestDesign(params: string | URLSearchParams, design: VestDesign): URLSearchParams {
  const next = new URLSearchParams(params);
  const entries: ReadonlyArray<readonly [string, string, string]> = [
    [PARAM.style, design.style, DEFAULT_VEST_DESIGN.style],
    [PARAM.lapelStyle, design.lapelStyle, DEFAULT_VEST_DESIGN.lapelStyle],
    [PARAM.fit, design.fit, DEFAULT_VEST_DESIGN.fit],
    [PARAM.lapel, design.lapel, DEFAULT_VEST_DESIGN.lapel],
    [PARAM.lining, design.lining, DEFAULT_VEST_DESIGN.lining],
    [PARAM.buttons, design.buttons, DEFAULT_VEST_DESIGN.buttons],
    [PARAM.pattern, design.pattern, DEFAULT_VEST_DESIGN.pattern],
    [PARAM.monogram, design.monogram.trim(), ''],
    [PARAM.interior, design.interior ? '1' : '', ''],
    [PARAM.shirt, design.shirt ? '1' : '', ''],
  ];
  for (const [name, value, fallback] of entries) {
    if (value === fallback) next.delete(name);
    else next.set(name, value);
  }
  return next;
}

/** Hex of an illustrative colour; the ids come from the same list, so a miss is a programming error. */
export function illustrativeHex(id: IllustrativeColorId): string {
  const color = ILLUSTRATIVE_COLORS.find((candidate) => candidate.id === id);
  if (color === undefined) throw new Error(`Unknown illustrative colour: ${id}`);
  return color.hex;
}

/**
 * Cloth colour before a Color is picked: illustrative black (docs/canonical/business/product-3d-viewer.md#vải-và-màu-minh-họa).
 */
export const DEFAULT_CLOTH_HEX = illustrativeHex('black');

/** Stable text for a design, to notice when it changed. */
export function vestDesignKey(design: VestDesign): string {
  return withVestDesign('', design).toString();
}
