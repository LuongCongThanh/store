import {
  BufferGeometry,
  CatmullRomCurve3,
  CylinderGeometry,
  Float32BufferAttribute,
  LatheGeometry,
  SphereGeometry,
  SplineCurve,
  TubeGeometry,
  Vector2,
  Vector3,
} from 'three';

import type { VestFit, VestLapelStyle, VestStyle } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';

/**
 * Procedural suit jacket for the PDP 3D view, built from three.js primitives so it needs no model file,
 * no licence and no network (the storefront also runs offline). It is an illustrative stand-in until the
 * shop's modelled Bộ vest arrives (docs/canonical/business/product-3d-viewer.md#model-người-mẫu-3d).
 *
 * The silhouette follows the Kiểu vest, Kiểu ve and Phom lists in docs/canonical/business/tailoring.md#kiểu-vest
 * (research: docs/supporting/research/atelier/suit-styles.md). It only illustrates them: no tailor has
 * checked these shapes, and the shop's real model replaces them.
 *
 * Units: the classic jacket is about 1.9 tall, centred on the origin, front facing +z. Its body is a
 * lathe (round) squashed into an ellipse, so the front surface at any (x, y) has a closed form: every
 * flat part (lapels, shirt, tie, pockets) is drawn in the xy plane and then wrapped onto that surface.
 */

export interface VestShape {
  readonly style: VestStyle;
  readonly lapelStyle: VestLapelStyle;
  readonly fit: VestFit;
}

export const DEFAULT_VEST_SHAPE: VestShape = { style: 'classic', lapelStyle: 'notch', fit: 'regular' };

/** Half-width (x) and half-depth (z) of the body relative to the lathe radius, per Phom. */
const BODY_SCALE: Record<VestFit, { readonly x: number; readonly z: number }> = {
  slim: { x: 1.03, z: 0.6 },
  regular: { x: 1.1, z: 0.62 },
  wide: { x: 1.19, z: 0.66 },
};

/** How much the waist (between hip and chest) is taken in, per Phom; 1 keeps the classic line. */
const WAIST_TAKE_IN: Record<VestFit, number> = { slim: 0.94, regular: 1, wide: 1.05 };

const NECK = 0.8;
const CLASSIC_HEM = -0.95;
const LONG_HEM = -1.4;

/** Body silhouette from hem to neck as (radius, height); the spline through it is the lathe profile. */
function bodyProfile({ style, fit }: VestShape): Array<readonly [number, number]> {
  const isItalian = style === 'italian';
  const waist = WAIST_TAKE_IN[fit] * (isItalian ? 0.97 : 1);
  const hem: Array<readonly [number, number]> =
    style === 'long'
      ? [
          [0.51, LONG_HEM],
          [0.5, -1.15],
          [0.48, -0.9],
        ]
      : [
          [0.47, CLASSIC_HEM],
          [0.48, -0.75],
        ];
  return [
    ...hem,
    [0.45 * waist, -0.45],
    [0.43 * waist, -0.2],
    [0.47 * Math.min(waist, 1.02), 0.1],
    [0.52, 0.35],
    [0.53, 0.5],
    // Vai độn (Anh, cổ điển) giữ rộng gần tới đường vai rồi mới thu vào cổ; vai Ý mềm, xuôi sớm hơn.
    isItalian ? [0.51, 0.6] : [0.525, 0.6],
    isItalian ? [0.45, 0.68] : [0.48, 0.68],
    [0.31, 0.755],
    [0.18, NECK],
  ];
}

/** Piecewise-linear x as a function of y, through (y, x) points sorted by y. */
function edgeAt(points: ReadonlyArray<readonly [number, number]>, y: number): number {
  const first = points[0];
  const last = points.at(-1);
  if (first === undefined || last === undefined) return 0;
  if (y <= first[0]) return first[1];
  for (let index = 1; index < points.length; index += 1) {
    const upper = points[index];
    const lower = points[index - 1];
    if (upper === undefined || lower === undefined || y > upper[0]) continue;
    const span = upper[0] - lower[0];
    return lower[1] + (upper[1] - lower[1]) * (span === 0 ? 0 : (y - lower[0]) / span);
  }
  return last[1];
}

interface Silhouette {
  readonly profile: readonly Vector2[];
  readonly scale: { readonly x: number; readonly z: number };
  readonly bounds: { readonly hem: number; readonly neck: number };
  readonly radiusAt: (y: number) => number;
  readonly surfaceZ: (x: number, y: number) => number;
}

function silhouette(shape: VestShape): Silhouette {
  const profile = new SplineCurve(bodyProfile(shape).map(([radius, height]) => new Vector2(radius, height))).getPoints(72);
  const scale = BODY_SCALE[shape.fit];
  const radiusAt = (y: number): number => {
    const first = profile[0];
    const last = profile.at(-1);
    if (first === undefined || last === undefined) return 0;
    if (y <= first.y) return first.x;
    if (y >= last.y) return last.x;
    for (let index = 1; index < profile.length; index += 1) {
      const upper = profile[index];
      const lower = profile[index - 1];
      if (upper === undefined || lower === undefined || y > upper.y) continue;
      const span = upper.y - lower.y;
      const t = span === 0 ? 0 : (y - lower.y) / span;
      return lower.x + (upper.x - lower.x) * t;
    }
    return last.x;
  };
  const surfaceZ = (x: number, y: number): number => {
    const radius = radiusAt(y);
    const share = Math.min(Math.abs(x) / (radius * scale.x), 1);
    return radius * scale.z * Math.sqrt(1 - share * share);
  };
  return { profile, scale, bounds: { hem: shape.style === 'long' ? LONG_HEM : CLASSIC_HEM, neck: NECK }, radiusAt, surfaceZ };
}

const DEFAULT_SILHOUETTE = silhouette(DEFAULT_VEST_SHAPE);

/** Bounds of the classic jacket; `VestGeometry.bounds` gives them for any shape. */
export const VEST_BOUNDS = DEFAULT_SILHOUETTE.bounds;

/** Lathe radius of the classic body at height `y`, clamped to the hem and the neck. */
export function bodyRadiusAt(y: number): number {
  return DEFAULT_SILHOUETTE.radiusAt(y);
}

/** Depth (z) of the classic body's front surface at (x, y); 0 outside the silhouette. */
export function frontSurfaceZ(x: number, y: number): number {
  return DEFAULT_SILHOUETTE.surfaceZ(x, y);
}

interface FrontBand {
  readonly bottom: number;
  readonly top: number;
  readonly left: (y: number) => number;
  readonly right: (y: number) => number;
  /** Distance in front of the body surface. */
  readonly lift: number;
}

/**
 * A region of the front between two edges, as a fine grid laid on the body surface. A flat shape with
 * vertices only at its corners would cut through the curved chest, so every grid point is placed on the
 * surface instead.
 */
function frontBand(surfaceZ: Silhouette['surfaceZ'], { bottom, top, left, right, lift }: FrontBand, rows = 48, columns = 10): BufferGeometry {
  const positions: number[] = [];
  const uvs: number[] = [];
  const indices: number[] = [];
  for (let row = 0; row <= rows; row += 1) {
    const y = bottom + ((top - bottom) * row) / rows;
    const xLeft = left(y);
    const xRight = right(y);
    for (let column = 0; column <= columns; column += 1) {
      const x = xLeft + ((xRight - xLeft) * column) / columns;
      positions.push(x, y, surfaceZ(x, y) + lift);
      uvs.push(x, y);
    }
  }
  const stride = columns + 1;
  for (let row = 0; row < rows; row += 1) {
    for (let column = 0; column < columns; column += 1) {
      const a = row * stride + column;
      const b = a + stride;
      indices.push(a, a + 1, b, a + 1, b + 1, b);
    }
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute('position', new Float32BufferAttribute(positions, 3));
  geometry.setAttribute('uv', new Float32BufferAttribute(uvs, 2));
  geometry.setIndex(indices);
  geometry.computeVertexNormals();
  return geometry;
}

/** Height of the V's point (the top button): a two-button front breaks low, a double-breasted one high. */
function vBottomOf(style: VestStyle): number {
  return style === 'double-breasted' ? -0.02 : -0.17;
}

/**
 * Outer edge of the right lapel and its collar as (y, x), from the V's point up. Notch (ve chữ K) has a
 * dent where lapel meets collar; peak (ve nhọn) points up and out at that height; shawl (ve khăn) is one
 * unbroken curve.
 */
function lapelOuterPoints(lapelStyle: VestLapelStyle, vBottom: number): ReadonlyArray<readonly [number, number]> {
  switch (lapelStyle) {
    case 'notch':
      return [
        [vBottom, 0.03],
        [0.49, 0.355],
        [0.545, 0.29],
        [0.565, 0.245],
        [0.7, 0.27],
        [0.8, 0.17],
      ];
    case 'peak':
      return [
        [vBottom, 0.03],
        [0.5, 0.36],
        [0.6, 0.43],
        [0.615, 0.25],
        [0.7, 0.27],
        [0.8, 0.17],
      ];
    case 'shawl':
      return [
        [vBottom, 0.03],
        [0.25, 0.22],
        [0.5, 0.31],
        [0.68, 0.27],
        [0.8, 0.17],
      ];
  }
}

/** Lapel width relative to the classic one: the Italian and double-breasted lapels are broader. */
const LAPEL_WIDTH: Record<VestStyle, number> = { classic: 1, italian: 1.1, 'double-breasted': 1.12, mandarin: 1, long: 1 };

const TIE_HALF_WIDTH: ReadonlyArray<readonly [number, number]> = [
  [-0.02, 0],
  [0.05, 0.045],
  [0.69, 0.02],
  [0.7, 0.032],
  [0.77, 0.03],
];

export interface Placement {
  readonly position: readonly [number, number, number];
  readonly rotation: readonly [number, number, number];
}

export interface VestGeometry {
  readonly bounds: { readonly hem: number; readonly neck: number };
  /** The jacket body; drawn twice, outside in the cloth and inside (back faces) in the lining. */
  readonly body: BufferGeometry;
  /** The back half of a lapelled collar, or the whole standing collar of a mandarin jacket. */
  readonly collar: BufferGeometry;
  /** True for the mandarin standing collar, drawn in the lapel cloth since it takes the lapel's place. */
  readonly isStandingCollar: boolean;
  /** Empty for the mandarin jacket, which has no lapels. */
  readonly lapels: readonly BufferGeometry[];
  readonly pocketFlaps: readonly BufferGeometry[];
  /** The V opening; `null` when the front closes to the neck. */
  readonly shirt: BufferGeometry | null;
  readonly tie: BufferGeometry | null;
  readonly frontEdges: readonly BufferGeometry[];
  readonly button: BufferGeometry;
  readonly buttons: readonly Placement[];
  readonly sleeve: BufferGeometry;
  /** Rounds the joint between the sleeve top and the shoulder. */
  readonly shoulder: BufferGeometry;
  readonly cuff: BufferGeometry;
  readonly sleeves: readonly Placement[];
  /** Where the monogram sits: on the lining inside the back, below the collar, facing the front. */
  readonly monogram: { readonly position: readonly [number, number, number]; readonly size: readonly [number, number] };
}

/**
 * Rescales a primitive's 0–1 UVs to scene units, so a texture repeat of `1 / tileUnits` draws a tile
 * of the same physical size on every part. `width` and `height` are the part's size along u and v.
 */
function uvInUnits(geometry: BufferGeometry, width: number, height: number): BufferGeometry {
  const uv = geometry.getAttribute('uv');
  for (let index = 0; index < uv.count; index += 1) {
    uv.setXY(index, uv.getX(index) * width, uv.getY(index) * height);
  }
  uv.needsUpdate = true;
  return geometry;
}

/** Perimeter of an ellipse (Ramanujan's approximation). */
function ellipsePerimeter(a: number, b: number): number {
  return Math.PI * (3 * (a + b) - Math.sqrt((3 * a + b) * (a + 3 * b)));
}

/** Sleeve length, from the shoulder point to the cuff; the sleeve mesh hangs down from its origin. */
export const SLEEVE_LENGTH = 1.28;

function tube(points: readonly Vector3[], radius: number): BufferGeometry {
  return new TubeGeometry(new CatmullRomCurve3([...points]), points.length * 2, radius, 6, false);
}

function buttonsOf(style: VestStyle, surfaceZ: Silhouette['surfaceZ']): Placement[] {
  const at = (x: number, y: number): Placement => ({ position: [x, y, surfaceZ(x, y) + 0.016], rotation: [0, 0, 0] });
  switch (style) {
    case 'classic':
    case 'italian':
      return [at(0, -0.24), at(0, -0.5)];
    case 'long':
      return [at(0, -0.24), at(0, -0.5), at(0, -0.76)];
    case 'double-breasted':
      // 6 khuy, hai hàng, hàng trên rộng hơn một chút như vest hai hàng thật.
      return [-0.08, -0.3, -0.52].flatMap((y, row) => {
        const x = row === 0 ? 0.15 : 0.13;
        return [at(x, y), at(-x, y)];
      });
    case 'mandarin':
      return [0.66, 0.4, 0.14, -0.12, -0.38].map((y) => at(0, y));
  }
}

/** Front closing edges below the lapels: cutaway curves, a double-breasted overlap or a straight placket. */
interface FrontEdgeOptions {
  readonly style: VestStyle;
  readonly surfaceZ: Silhouette['surfaceZ'];
  readonly hem: number;
  /** Height of the V's point, where the lapels end. */
  readonly vBottom: number;
}

function frontEdgesOf({ style, surfaceZ, hem, vBottom }: FrontEdgeOptions): BufferGeometry[] {
  const onSurface = (x: number, y: number, lift: number): Vector3 => new Vector3(x, y, surfaceZ(x, y) + lift);
  const edges: BufferGeometry[] = [];
  if (style === 'mandarin') {
    // Nẹp thẳng từ cổ xuống gấu, bo nhẹ ở gấu.
    edges.push(
      tube(
        Array.from({ length: 24 }, (_, index) => {
          const t = index / 23;
          const y = NECK + (hem - NECK) * t;
          return onSurface(0.012 + 0.08 * Math.max(0, t - 0.85) ** 2 * 40, y, 0.004);
        }),
        0.005,
      ),
    );
  } else if (style === 'double-breasted') {
    // Vạt trên đè vạt dưới: từ chân ve xiên ra rồi thẳng xuống gấu.
    const lapelX = 0.03;
    edges.push(
      tube(
        [
          onSurface(lapelX, vBottom, 0.004),
          onSurface(0.2, vBottom - 0.1, 0.004),
          ...Array.from({ length: 10 }, (_, index) => onSurface(0.2, vBottom - 0.2 - ((vBottom - 0.2 - hem) * index) / 9, 0.004)),
        ],
        0.005,
      ),
    );
  } else {
    for (const side of [1, -1] as const) {
      // Vạt trước cắt chéo từ cúc dưới ra gấu.
      edges.push(
        tube(
          Array.from({ length: 12 }, (_, index) => {
            const t = index / 11;
            const y = -0.2 + (hem + 0.2) * t;
            return onSurface(side * (0.012 + 0.15 * t * t), y, 0.004);
          }),
          0.005,
        ),
      );
    }
  }
  return edges;
}

export function buildVestGeometry(shape: VestShape = DEFAULT_VEST_SHAPE): VestGeometry {
  const { profile, scale, bounds, radiusAt, surfaceZ } = silhouette(shape);
  const band = (options: FrontBand, rows?: number, columns?: number): BufferGeometry => frontBand(surfaceZ, options, rows, columns);
  const hasLapels = shape.style !== 'mandarin';
  const vBottom = vBottomOf(shape.style);
  const vHalfWidth = (y: number): number => (0.125 * (y - vBottom)) / (NECK - vBottom);
  const outerPoints = lapelOuterPoints(shape.lapelStyle, vBottom);
  const width = LAPEL_WIDTH[shape.style];
  const lapelOuter = (y: number): number => vHalfWidth(y) + (edgeAt(outerPoints, y) - vHalfWidth(y)) * width;

  const body = new LatheGeometry([...profile], 72);
  body.scale(scale.x, 1, scale.z);
  const chestRadius = radiusAt(0.35);
  uvInUnits(body, ellipsePerimeter(chestRadius * scale.x, chestRadius * scale.z), bounds.neck - bounds.hem);

  // Cổ có ve: nửa ống quanh gáy, phía sau (z âm). Cổ trụ: cả vòng cổ đứng, cao hơn.
  const collar = hasLapels
    ? new CylinderGeometry(0.2, 0.185, 0.08, 32, 1, true, Math.PI / 2, Math.PI)
    : new CylinderGeometry(0.19, 0.2, 0.1, 40, 1, true);
  collar.scale(scale.x, 1, hasLapels ? 0.7 : 0.78);
  collar.translate(0, NECK + (hasLapels ? 0.01 : 0.035), 0);
  uvInUnits(collar, Math.PI * (hasLapels ? 0.2 : 0.4), 0.1);

  const lapel = (side: 1 | -1): BufferGeometry => {
    const inner = (y: number): number => side * vHalfWidth(y);
    const outer = (y: number): number => side * lapelOuter(y);
    // Nhiều hàng lưới để mũi ve nhọn (đoạn gần như nằm ngang) không bị làm tròn.
    return band({ bottom: vBottom, top: NECK, left: side === 1 ? inner : outer, right: side === 1 ? outer : inner, lift: 0.012 }, 120);
  };

  const along = (side: 1 | -1, edge: (y: number) => number, steps = 80): BufferGeometry =>
    tube(
      Array.from({ length: steps + 1 }, (_, index) => {
        const y = vBottom + ((NECK - vBottom) * index) / steps;
        const x = side * edge(y);
        return new Vector3(x, y, surfaceZ(x, y) + 0.016);
      }),
      0.0035,
    );

  const frontEdges = frontEdgesOf({ style: shape.style, surfaceZ, hem: bounds.hem, vBottom });
  if (hasLapels) {
    for (const side of [1, -1] as const) frontEdges.push(along(side, lapelOuter), along(side, vHalfWidth));
  }

  const shoulderY = shape.style === 'italian' ? 0.55 : 0.565;
  const sleeveX = radiusAt(0.6) * scale.x - 0.002;

  const sleeve = new CylinderGeometry(0.14, 0.105, SLEEVE_LENGTH, 28, 1, false);
  sleeve.translate(0, -SLEEVE_LENGTH / 2, 0);
  sleeve.scale(1, 1, 0.85);
  uvInUnits(sleeve, ellipsePerimeter(0.1225, 0.1225 * 0.85), SLEEVE_LENGTH);

  const shoulder = new SphereGeometry(0.14, 24, 16);
  // Đầu tay áo phẳng như có độn vai; vai Ý không độn nên tròn hơn.
  shoulder.scale(1, shape.style === 'italian' ? 0.72 : 0.55, 0.85);
  uvInUnits(shoulder, ellipsePerimeter(0.14, 0.12), Math.PI * 0.14);

  const cuff = new CylinderGeometry(0.098, 0.098, 0.05, 24, 1, false);
  cuff.translate(0, -SLEEVE_LENGTH - 0.02, 0);
  cuff.scale(1, 1, 0.85);

  const button = new CylinderGeometry(0.026, 0.026, 0.012, 20);
  button.rotateX(Math.PI / 2);

  const patch = (centerX: number, centerY: number, patchWidth: number, height: number): BufferGeometry =>
    band(
      {
        bottom: centerY - height / 2,
        top: centerY + height / 2,
        left: () => centerX - patchWidth / 2,
        right: () => centerX + patchWidth / 2,
        lift: 0.008,
      },
      4,
      12,
    );
  const pocketX = 0.27 * (scale.x / BODY_SCALE.regular.x);
  const hipPocketY = shape.style === 'long' ? -0.62 : -0.56;

  return {
    bounds,
    body,
    collar,
    isStandingCollar: !hasLapels,
    lapels: hasLapels ? [lapel(1), lapel(-1)] : [],
    pocketFlaps: [
      patch(pocketX, hipPocketY, 0.25, 0.055),
      patch(-pocketX, hipPocketY, 0.25, 0.055),
      // Túi ngực bên trái người mặc, tức bên phải người xem.
      patch(pocketX, 0.24, 0.13, 0.022),
    ],
    shirt: hasLapels
      ? band({ bottom: vBottom, top: NECK, left: (y) => -vHalfWidth(y) - 0.01, right: (y) => vHalfWidth(y) + 0.01, lift: 0.004 })
      : null,
    tie: hasLapels
      ? band({ bottom: -0.02, top: 0.77, left: (y) => -edgeAt(TIE_HALF_WIDTH, y), right: (y) => edgeAt(TIE_HALF_WIDTH, y), lift: 0.008 }, 48, 4)
      : null,
    frontEdges,
    button,
    buttons: buttonsOf(shape.style, surfaceZ),
    sleeve,
    shoulder,
    cuff,
    sleeves: [
      { position: [sleeveX, shoulderY, 0], rotation: [0, 0, 0.05] },
      { position: [-sleeveX, shoulderY, 0], rotation: [0, 0, -0.05] },
    ],
    monogram: { position: [0, 0.5, -surfaceZ(0, 0.5) + 0.02], size: [0.38, 0.095] },
  };
}

export function disposeVestGeometry(geometry: VestGeometry): void {
  const all = [
    geometry.body,
    geometry.collar,
    ...geometry.lapels,
    ...geometry.pocketFlaps,
    geometry.shirt,
    geometry.tie,
    ...geometry.frontEdges,
    geometry.button,
    geometry.sleeve,
    geometry.shoulder,
    geometry.cuff,
  ];
  for (const part of all) part?.dispose();
}
