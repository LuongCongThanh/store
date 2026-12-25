import type { BufferGeometry } from 'three';
import { describe, expect, it } from 'vitest';

import {
  bodyRadiusAt,
  buildVestGeometry,
  DEFAULT_VEST_SHAPE,
  frontSurfaceZ,
  VEST_BOUNDS,
} from '@/app/[locale]/(shop)/products/_lib/components/detail/vestGeometry';

/** Smallest distance of any vertex in front of the body surface; negative means it sinks into the body. */
function minLiftAboveBody(geometry: BufferGeometry): number {
  const positions = geometry.getAttribute('position');
  let lowest = Number.POSITIVE_INFINITY;
  for (let index = 0; index < positions.count; index += 1) {
    const lift = positions.getZ(index) - frontSurfaceZ(positions.getX(index), positions.getY(index));
    lowest = Math.min(lowest, lift);
  }
  return lowest;
}

describe('bodyRadiusAt', () => {
  it('clamps below the hem and above the neck', () => {
    expect(bodyRadiusAt(VEST_BOUNDS.hem - 1)).toBeCloseTo(bodyRadiusAt(VEST_BOUNDS.hem));
    expect(bodyRadiusAt(VEST_BOUNDS.neck + 1)).toBeCloseTo(bodyRadiusAt(VEST_BOUNDS.neck));
  });

  it('is wider at the chest than at the waist and the neck', () => {
    expect(bodyRadiusAt(0.4)).toBeGreaterThan(bodyRadiusAt(-0.2));
    expect(bodyRadiusAt(0.4)).toBeGreaterThan(bodyRadiusAt(VEST_BOUNDS.neck));
  });
});

describe('frontSurfaceZ', () => {
  it('is deepest at the centre line and zero past the side of the body', () => {
    expect(frontSurfaceZ(0, 0.3)).toBeGreaterThan(frontSurfaceZ(0.3, 0.3));
    expect(frontSurfaceZ(5, 0.3)).toBe(0);
  });

  it('is symmetric left to right', () => {
    expect(frontSurfaceZ(-0.2, 0.1)).toBeCloseTo(frontSurfaceZ(0.2, 0.1));
  });
});

describe('buildVestGeometry', () => {
  const vest = buildVestGeometry();

  it.each([
    ['shirt', vest.shirt ?? undefined],
    ['tie', vest.tie ?? undefined],
    ['right lapel', vest.lapels[0]],
    ['left lapel', vest.lapels[1]],
    ['breast pocket', vest.pocketFlaps[2]],
  ])('keeps every point of the %s in front of the curved chest', (_name, part) => {
    expect(part).toBeDefined();
    if (part === undefined) return;

    expect(minLiftAboveBody(part)).toBeGreaterThan(0);
  });

  it('draws the tie over the shirt and the lapels over both', () => {
    const [lapel] = vest.lapels;
    const { shirt, tie } = vest;
    expect(lapel).toBeDefined();
    expect(shirt).not.toBeNull();
    expect(tie).not.toBeNull();
    if (lapel === undefined || shirt === null || tie === null) return;

    expect(minLiftAboveBody(tie)).toBeGreaterThan(minLiftAboveBody(shirt));
    expect(minLiftAboveBody(lapel)).toBeGreaterThan(minLiftAboveBody(tie));
  });

  it('places one sleeve on each side and the buttons on the centre line', () => {
    expect(vest.sleeves.map((sleeve) => Math.sign(sleeve.position[0]))).toEqual([1, -1]);
    expect(vest.buttons.every((button) => button.position[0] === 0)).toBe(true);
  });
});

describe('buildVestGeometry for each Kiểu vest', () => {
  const build = (shape: Partial<typeof DEFAULT_VEST_SHAPE>): ReturnType<typeof buildVestGeometry> =>
    buildVestGeometry({ ...DEFAULT_VEST_SHAPE, ...shape });

  it('gives a double-breasted jacket six buttons in two rows', () => {
    const { buttons } = build({ style: 'double-breasted' });

    expect(buttons).toHaveLength(6);
    expect(new Set(buttons.map((button) => Math.sign(button.position[0])))).toEqual(new Set([1, -1]));
  });

  it('gives a mandarin jacket a standing collar, no lapels and no V opening', () => {
    const vest = build({ style: 'mandarin', lapelStyle: 'peak' });

    expect(vest.isStandingCollar).toBe(true);
    expect(vest.lapels).toHaveLength(0);
    expect(vest.shirt).toBeNull();
    expect(vest.tie).toBeNull();
  });

  it('makes the long jacket reach lower than the classic one', () => {
    expect(build({ style: 'long' }).bounds.hem).toBeLessThan(build({}).bounds.hem);
  });

  it('sets the sleeves further out as the fit widens', () => {
    const sleeveX = (fit: typeof DEFAULT_VEST_SHAPE.fit): number => build({ fit }).sleeves[0]?.position[0] ?? 0;

    expect(sleeveX('slim')).toBeLessThan(sleeveX('regular'));
    expect(sleeveX('regular')).toBeLessThan(sleeveX('wide'));
  });

  it.each(['notch', 'peak', 'shawl'] as const)('keeps a %s lapel in front of the chest', (lapelStyle) => {
    const [lapel] = build({ lapelStyle }).lapels;
    expect(lapel).toBeDefined();
    if (lapel === undefined) return;

    expect(minLiftAboveBody(lapel)).toBeGreaterThan(0);
  });
});
