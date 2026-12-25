import { describe, expect, it } from 'vitest';

import {
  DEFAULT_VEST_DESIGN,
  isVestCategoryTrail,
  MONOGRAM_MAX_LENGTH,
  parseVestDesign,
  sanitizeMonogram,
  withVestDesign,
} from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';

describe('parseVestDesign', () => {
  it('returns the default design for a URL without design params', () => {
    expect(parseVestDesign(new URLSearchParams('color=BLK'))).toEqual(DEFAULT_VEST_DESIGN);
  });

  it('reads every design param', () => {
    const params = new URLSearchParams(
      'style=double-breasted&lapelStyle=peak&fit=slim&lapel=navy&lining=beige&buttons=gilt&pattern=glen-check&monogram=T.L.C&inside=1&shirt=1',
    );

    expect(parseVestDesign(params)).toEqual({
      style: 'classic',
      lapelStyle: 'peak',
      fit: 'slim',
      lapel: 'navy',
      lining: 'beige',
      buttons: 'gilt',
      pattern: 'glen-check',
      monogram: 'T.L.C',
      interior: true,
      shirt: true,
    });
  });

  it.each([
    ['style', 'style=tuxedo', 'style', 'classic'],
    ['style not yet confirmed by the tailor', 'style=double-breasted', 'style', 'classic'],
    ['lapelStyle', 'lapelStyle=wide', 'lapelStyle', 'notch'],
    ['fit', 'fit=oversize', 'fit', 'regular'],
    ['lapel', 'lapel=red', 'lapel', 'match'],
    ['lining', 'lining=match', 'lining', 'charcoal'],
    ['buttons', 'buttons=pearl', 'buttons', 'horn-dark'],
    ['pattern', 'pattern=tartan', 'pattern', 'plain'],
    ['inside', 'inside=yes', 'interior', false],
  ] as const)('falls back to the default for an unknown %s value', (_name, query, key, expected) => {
    expect(parseVestDesign(new URLSearchParams(query))[key]).toBe(expected);
  });

  it('cleans a monogram taken from the URL', () => {
    expect(parseVestDesign(new URLSearchParams('monogram=<b>An</b>')).monogram).toBe('bAnb');
  });
});

describe('withVestDesign', () => {
  it('keeps unrelated params and writes only the values that differ from the default', () => {
    const next = withVestDesign('color=BLK&lining=navy', { ...DEFAULT_VEST_DESIGN, pattern: 'windowpane' });

    expect(next.toString()).toBe('color=BLK&pattern=windowpane');
  });

  it('round-trips a design through the URL', () => {
    const design = {
      style: 'classic',
      lapelStyle: 'shawl',
      fit: 'wide',
      lapel: 'olive',
      lining: 'brown',
      buttons: 'tonal',
      pattern: 'tweed',
      monogram: 'Thành',
      interior: true,
      shirt: true,
    } as const;

    expect(parseVestDesign(withVestDesign('', design))).toEqual(design);
  });
});

describe('sanitizeMonogram', () => {
  it.each([
    ['keeps Vietnamese letters', 'Trần Thị Ánh', 'Trần Thị Ánh'],
    ['drops symbols outside the allowed set', 'A+B=C!', 'ABC'],
    ["keeps . & ' and -", "T.&'-L", "T.&'-L"],
    ['collapses runs of spaces and trims the start', '  A   B', 'A B'],
  ])('%s', (_case, raw, expected) => {
    expect(sanitizeMonogram(raw)).toBe(expected);
  });

  it(`stops at ${String(MONOGRAM_MAX_LENGTH)} characters`, () => {
    expect(sanitizeMonogram('ABCDEFGHIJKLMNOP')).toHaveLength(MONOGRAM_MAX_LENGTH);
  });
});

describe('isVestCategoryTrail', () => {
  it('accepts a Product in the vest Category or one of its children', () => {
    expect(isVestCategoryTrail([{ slug: 'bo-vest' }])).toBe(true);
    expect(isVestCategoryTrail([{ slug: 'bo-vest' }, { slug: 'vest-cuoi' }])).toBe(true);
  });

  it('rejects any other Category and an unknown trail', () => {
    expect(isVestCategoryTrail([{ slug: 'giay' }])).toBe(false);
    expect(isVestCategoryTrail([])).toBe(false);
  });
});
