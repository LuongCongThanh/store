'use client';

import { useEffect, useMemo, useRef, useState } from 'react';

import { ContactShadows, Environment, Lightformer } from '@react-three/drei';
import { Canvas, useFrame } from '@react-three/fiber';
import { Hand, RotateCcw, RotateCw, X } from 'lucide-react';
import { useTranslations } from 'next-intl';
import type { BufferGeometry, Group, Material, Object3D, Texture } from 'three';
import {
  BackSide,
  CanvasTexture,
  Color,
  DataTexture,
  DoubleSide,
  LinearMipmapLinearFilter,
  MathUtils,
  Mesh,
  MeshPhysicalMaterial,
  MeshStandardMaterial,
  NeutralToneMapping,
  NoColorSpace,
  Plane,
  RepeatWrapping,
  SRGBColorSpace,
  TextureLoader,
  Vector2,
  Vector3,
} from 'three';

import {
  CLOTH_TILE_PX,
  CLOTH_TILE_UNITS,
  clothPixels,
  WEAVE_TILE_PX,
  WEAVE_TILE_UNITS,
  weaveNormalPixels,
} from '@/app/[locale]/(shop)/products/_lib/components/detail/fabricTexture';
import type { VestGeometry } from '@/app/[locale]/(shop)/products/_lib/components/detail/vestGeometry';
import { buildVestGeometry, disposeVestGeometry } from '@/app/[locale]/(shop)/products/_lib/components/detail/vestGeometry';
import {
  applyVestMaterials,
  fitModelToViewer,
  vestModelUrl,
  VIEWER_JACKET_HEIGHT,
} from '@/app/[locale]/(shop)/products/_lib/components/detail/vestModel';
import type { VestButton, VestDesign } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { DEFAULT_CLOTH_HEX, illustrativeHex } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { cn } from '@/shared/styles/cn';

interface ProductViewer3DProps {
  /** Hex of the selected Color; `null` before one is picked. */
  readonly color: string | null;
  readonly design: VestDesign;
  /** Object URL of a fabric photo the shopper picked; replaces the generated cloth while set. */
  readonly fabricImageUrl: string | null;
}

const SHIRT_HEX = '#F2F1EC';
const TIE_HEX = '#2B2D33';

/** A three-quarter view reads the lapels and the side of the jacket at once. */
const INITIAL_ANGLE = -0.35;
const KEY_STEP = Math.PI / 8;
const DRAG_RADIANS_PER_PX = 0.012;
const ROTATION_EASING = 8;

/** Turns of the jacket the view buttons jump to; "front" is the three-quarter start. */
const VIEWS = [
  { id: 'front', radians: INITIAL_ANGLE },
  { id: 'side', radians: -Math.PI / 2 },
  { id: 'back', radians: Math.PI },
] as const;
type ViewId = (typeof VIEWS)[number]['id'];

/** The nearest equivalent of `target` to `current`, so a jump turns the short way round. */
function nearestTurn(current: number, target: number): number {
  const turn = Math.PI * 2;
  return target + Math.round((current - target) / turn) * turn;
}

/** Centre height of the classic jacket, which the viewer frames; a longer one is scaled to the same box. */
const FRAMED_CENTER = -0.075;

/** Where the jacket is turning to; the drag, keys and buttons write it, the frame loop eases towards it. */
interface RotationTarget {
  radians: number;
}

interface ButtonFinish {
  readonly color: string;
  readonly roughness: number;
  readonly metalness: number;
}

/** `tonal` buttons take a darker shade of the cloth, so they need it. */
function buttonFinish(button: VestButton, clothHex: string): ButtonFinish {
  switch (button) {
    case 'horn-dark':
      return { color: '#151413', roughness: 0.3, metalness: 0.1 };
    case 'horn-brown':
      return { color: '#5B3A24', roughness: 0.35, metalness: 0.05 };
    case 'gilt':
      return { color: '#B8913F', roughness: 0.3, metalness: 0.85 };
    case 'tonal':
      return { color: `#${new Color(clothHex).multiplyScalar(0.7).getHexString()}`, roughness: 0.45, metalness: 0 };
  }
}

/** The lining seen through the open V, in the shadow inside the jacket. */
function insideHex(liningHex: string): string {
  return `#${new Color(liningHex).multiplyScalar(0.5).getHexString()}`;
}

/** Scene units one photo of a fabric covers: about 15 cm, a typical swatch photo. */
const FABRIC_PHOTO_UNITS = 0.3;

interface LoadedFabric {
  readonly url: string;
  readonly texture: Texture;
}

/** Loads the shopper's fabric photo as a tiling texture; `null` while loading, on error or with no photo. */
function useFabricImage(url: string | null): Texture | null {
  const [loaded, setLoaded] = useState<LoadedFabric | null>(null);

  useEffect(() => {
    if (url === null) return undefined;
    let isCurrent = true;
    let texture: Texture | null = null;
    new TextureLoader()
      .loadAsync(url)
      .then((result) => {
        result.wrapS = RepeatWrapping;
        result.wrapT = RepeatWrapping;
        result.repeat.setScalar(1 / FABRIC_PHOTO_UNITS);
        result.colorSpace = SRGBColorSpace;
        result.anisotropy = 4;
        texture = result;
        if (isCurrent) setLoaded({ url, texture: result });
        else result.dispose();
      })
      .catch(() => {
        // Ảnh hỏng thì giữ vải sinh sẵn; ô tải ảnh đã lọc định dạng nên hiếm khi xảy ra.
      });
    return () => {
      isCurrent = false;
      texture?.dispose();
    };
  }, [url]);

  return loaded !== null && loaded.url === url ? loaded.texture : null;
}

/** Frees what a loaded model owns; the design's own materials are disposed by `useModelMaterials`. */
function disposeModel(root: Object3D, keep: ReadonlySet<Material>): void {
  root.traverse((object) => {
    if (!(object instanceof Mesh)) return;
    // instanceof Mesh thu hẹp về Mesh<any, any>; kiểu mặc định của Mesh là đúng cho model glTF.
    const { geometry, material } = object as Mesh;
    geometry.dispose();
    const materials = Array.isArray(material) ? material : [material];
    materials
      .filter((material) => !keep.has(material))
      .forEach((material) => {
        material.dispose();
      });
  });
}

/**
 * The made-to-order jacket model, or `null` while it loads or when the file is missing or broken:
 * the viewer then shows the code-built jacket, so a PDP never waits on or breaks over the model.
 */
function useVestModel(url: string, keep: ReadonlySet<Material>): Object3D | null {
  const [model, setModel] = useState<Object3D | null>(null);

  useEffect(() => {
    let loaded: Object3D | null = null;
    let isCancelled = false;
    // Nạp động để three/examples chỉ tải khi viewer chạy.
    import('three/examples/jsm/loaders/GLTFLoader.js')
      .then(async ({ GLTFLoader }) => new GLTFLoader().loadAsync(url))
      .then((gltf) => {
        if (isCancelled) {
          disposeModel(gltf.scene, keep);
          return;
        }
        fitModelToViewer(gltf.scene);
        loaded = gltf.scene;
        setModel(gltf.scene);
      })
      .catch(() => {
        // Chưa có file model (404) hoặc file hỏng: giữ áo dựng bằng code, không báo lỗi cho khách.
        if (!isCancelled) setModel(null);
      });
    return () => {
      isCancelled = true;
      if (loaded !== null) disposeModel(loaded, keep);
    };
  }, [url, keep]);

  return model;
}

/** Concrete types so the design can be set on them; still a `VestModelMaterials` by shape. */
interface ModelMaterialSet {
  readonly body: MeshPhysicalMaterial;
  readonly sleeves: MeshPhysicalMaterial;
  readonly lapel: MeshPhysicalMaterial;
  readonly lapelContrast: MeshPhysicalMaterial;
  readonly lining: MeshStandardMaterial;
  readonly buttons: MeshStandardMaterial;
  readonly shirt: MeshStandardMaterial;
}

/** One set of materials for the loaded model, updated in place as the design changes. */
function useModelMaterials(): ModelMaterialSet {
  const materials = useMemo(
    () => ({
      body: new MeshPhysicalMaterial(),
      sleeves: new MeshPhysicalMaterial(),
      lapel: new MeshPhysicalMaterial(),
      lapelContrast: new MeshPhysicalMaterial(),
      lining: new MeshStandardMaterial({ side: DoubleSide, roughness: 0.45 }),
      buttons: new MeshStandardMaterial(),
      shirt: new MeshStandardMaterial({ color: SHIRT_HEX, roughness: 0.7 }),
    }),
    [],
  );
  useEffect(
    () => () => {
      Object.values(materials).forEach((material) => {
        material.dispose();
      });
    },
    [materials],
  );
  return materials;
}

function edgeHex(clothHex: string): string {
  return `#${new Color(clothHex).multiplyScalar(0.55).getHexString()}`;
}

function tiledTexture(pixels: Uint8Array, size: number, tileUnits: number, isColor: boolean): DataTexture {
  const texture = new DataTexture(pixels, size, size);
  texture.wrapS = RepeatWrapping;
  texture.wrapT = RepeatWrapping;
  texture.repeat.setScalar(1 / tileUnits);
  texture.colorSpace = isColor ? SRGBColorSpace : NoColorSpace;
  texture.minFilter = LinearMipmapLinearFilter;
  texture.generateMipmaps = true;
  texture.anisotropy = 4;
  texture.needsUpdate = true;
  return texture;
}

/** A texture made during render and disposed when its inputs change or the viewer unmounts. */
function useDisposable<T extends Texture | null>(texture: T): T {
  useEffect(
    () => () => {
      texture?.dispose();
    },
    [texture],
  );
  return texture;
}

/** Light thread on a dark lining, dark thread on a light one. */
function threadColor(liningHex: string): string {
  const { r, g, b } = new Color(liningHex);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.35 ? '#E8D9B0' : '#2A2622';
}

const MONOGRAM_CANVAS = { width: 512, height: 128 } as const;

function monogramTexture(text: string, liningHex: string): CanvasTexture | null {
  if (text === '') return null;
  const canvas = document.createElement('canvas');
  canvas.width = MONOGRAM_CANVAS.width;
  canvas.height = MONOGRAM_CANVAS.height;
  const context = canvas.getContext('2d');
  if (context === null) return null;
  context.fillStyle = threadColor(liningHex);
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  context.font = 'italic 600 72px Georgia, "Times New Roman", serif';
  // Chữ dài thì thu nhỏ cho vừa khung thêu thay vì tràn ra ngoài.
  const scale = Math.min(1, (MONOGRAM_CANVAS.width * 0.9) / context.measureText(text).width);
  context.font = `italic 600 ${String(Math.floor(72 * scale))}px Georgia, "Times New Roman", serif`;
  context.fillText(text, MONOGRAM_CANVAS.width / 2, MONOGRAM_CANVAS.height / 2);
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  texture.anisotropy = 4;
  return texture;
}

/** Degrees in 0–359 for the slider value, whatever the number of turns. */
function toDegrees(radians: number): number {
  const degrees = Math.round(MathUtils.radToDeg(radians)) % 360;
  return degrees < 0 ? degrees + 360 : degrees;
}

/** Keeps the back of the jacket, in the jacket's own space: points with z below the plane stay. */
const CUTAWAY = new Plane(new Vector3(0, 0, -1), 0.02);

/** Scale and lift that frame a jacket of any length in the box the classic jacket fills. */
function framing(bounds: VestGeometry['bounds']): { readonly scale: number; readonly offset: number } {
  // Vest dài cao hơn khung: thu nhỏ và nâng lên để gấu và cổ vẫn trong khung như áo cổ điển.
  const scale = Math.min(1, VIEWER_JACKET_HEIGHT / (bounds.neck - bounds.hem + 0.15));
  return { scale, offset: scale * (-(bounds.hem + bounds.neck) / 2 + FRAMED_CENTER) };
}

interface VOpeningProps {
  readonly shirt: BufferGeometry | null;
  readonly tie: BufferGeometry | null;
  readonly hasShirt: boolean;
  readonly liningHex: string;
}

/** What shows in the V between the lapels: a shirt and tie, or the shadowed lining when there is no shirt. */
function VOpening({ shirt, tie, hasShirt, liningHex }: VOpeningProps): React.JSX.Element | null {
  if (shirt === null) return null;
  if (!hasShirt) {
    // Không mặc sơ mi: khoảng chữ V nhìn vào trong áo, nên tô màu lót tối như bóng bên trong.
    return (
      <mesh geometry={shirt}>
        <meshStandardMaterial color={insideHex(liningHex)} roughness={0.8} side={DoubleSide} />
      </mesh>
    );
  }
  return (
    <>
      <mesh geometry={shirt}>
        <meshStandardMaterial color={SHIRT_HEX} roughness={0.7} side={DoubleSide} />
      </mesh>
      {tie === null ? null : (
        <mesh geometry={tie}>
          <meshStandardMaterial color={TIE_HEX} roughness={0.45} side={DoubleSide} />
        </mesh>
      )}
    </>
  );
}

interface VestProps {
  readonly clothHex: string;
  readonly design: VestDesign;
  readonly fabricImageUrl: string | null;
  readonly rotation: React.RefObject<RotationTarget>;
}

function Vest({ clothHex, design, fabricImageUrl, rotation }: VestProps): React.JSX.Element {
  const group = useRef<Group>(null);
  const angle = useRef(INITIAL_ANGLE);
  const cutaway = useMemo(() => CUTAWAY.clone(), []);
  const { style, lapelStyle, fit } = design;
  const geometry = useMemo(() => buildVestGeometry({ style, lapelStyle, fit }), [style, lapelStyle, fit]);
  const frame = framing(geometry.bounds);
  const liningHex = illustrativeHex(design.lining);
  const lapelHex = design.lapel === 'match' ? null : illustrativeHex(design.lapel);

  const fabricMap = useFabricImage(fabricImageUrl);
  const clothMap = useDisposable(
    useMemo(() => tiledTexture(clothPixels(clothHex, design.pattern), CLOTH_TILE_PX, CLOTH_TILE_UNITS, true), [clothHex, design.pattern]),
  );
  const weave = useDisposable(
    useMemo(() => tiledTexture(weaveNormalPixels(design.pattern), WEAVE_TILE_PX, WEAVE_TILE_UNITS, false), [design.pattern]),
  );
  const monogram = useDisposable(useMemo(() => monogramTexture(design.monogram, liningHex), [design.monogram, liningHex]));
  const modelMaterials = useModelMaterials();
  const ownMaterials = useMemo<ReadonlySet<Material>>(() => new Set(Object.values(modelMaterials)), [modelMaterials]);
  const model = useVestModel(vestModelUrl(style, fit), ownMaterials);

  useEffect(
    () => () => {
      disposeVestGeometry(geometry);
    },
    [geometry],
  );

  useFrame((_state, delta) => {
    angle.current = MathUtils.damp(angle.current, rotation.current.radians, ROTATION_EASING, Math.min(delta, 0.05));
    if (group.current === null) return;
    group.current.rotation.y = angle.current;
    group.current.updateMatrixWorld();
    cutaway.copy(CUTAWAY).applyMatrix4(group.current.matrixWorld);
  });

  const clipping = design.interior ? [cutaway] : [];
  const normalScale = new Vector2(0.35, 0.35);
  const clothProps = {
    map: fabricMap ?? clothMap,
    normalMap: weave,
    normalScale,
    roughness: 0.82,
    sheen: 0.6,
    sheenRoughness: 0.5,
    sheenColor: '#ffffff',
  } as const;
  const button = buttonFinish(design.buttons, clothHex);
  const isFrontVisible = !design.interior;

  useEffect(() => {
    if (model === null) return;
    const { body, sleeves, lapelContrast, lining, buttons, shirt } = modelMaterials;
    body.setValues({ ...clothProps, normalScale: new Vector2(0.35, 0.35), clippingPlanes: clipping });
    sleeves.setValues({ ...clothProps, normalScale: new Vector2(0.35, 0.35) });
    lapelContrast.setValues({ ...clothProps, map: null, color: lapelHex ?? '#ffffff', normalScale: new Vector2(0.35, 0.35) });
    lining.color.set(liningHex);
    buttons.setValues({ color: button.color, roughness: button.roughness, metalness: button.metalness });
    [body, sleeves, lapelContrast, lining, buttons, shirt].forEach((material) => {
      material.needsUpdate = true;
    });
    applyVestMaterials(
      model,
      { ...modelMaterials, lapel: lapelHex === null ? body : lapelContrast },
      { hasShirt: design.shirt, isInteriorShown: design.interior },
    );
    // clothProps và clipping được dựng lại mỗi lần render từ các giá trị bên dưới.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    model,
    modelMaterials,
    fabricMap,
    clothMap,
    weave,
    lapelHex,
    liningHex,
    button.color,
    button.roughness,
    button.metalness,
    design.shirt,
    design.interior,
  ]);

  return (
    <group ref={group} position={[0, 0.06, 0]}>
      {model === null ? (
        <group scale={frame.scale} position={[0, frame.offset, 0]}>
          <mesh geometry={geometry.body}>
            <meshPhysicalMaterial {...clothProps} clippingPlanes={clipping} />
          </mesh>
          <mesh geometry={geometry.body}>
            <meshStandardMaterial color={liningHex} roughness={0.45} side={BackSide} clippingPlanes={clipping} />
          </mesh>
          <mesh geometry={geometry.collar}>
            {/* Cổ trụ thay chỗ của ve, nên nhận màu ve tương phản khi có. */}
            <meshPhysicalMaterial
              {...clothProps}
              {...(geometry.isStandingCollar && lapelHex !== null ? { map: null, color: lapelHex, roughness: 0.6, sheen: 0.9 } : {})}
              side={DoubleSide}
            />
          </mesh>

          {monogram !== null && design.interior ? (
            <mesh position={[...geometry.monogram.position]}>
              <planeGeometry args={[...geometry.monogram.size]} />
              <meshStandardMaterial map={monogram} transparent roughness={0.6} polygonOffset polygonOffsetFactor={-1} />
            </mesh>
          ) : null}

          {isFrontVisible ? (
            <>
              <VOpening shirt={geometry.shirt} tie={geometry.tie} hasShirt={design.shirt} liningHex={liningHex} />
              {geometry.lapels.map((lapel) => (
                <mesh key={lapel.uuid} geometry={lapel}>
                  {lapelHex === null ? (
                    <meshPhysicalMaterial {...clothProps} roughness={0.7} sheen={0.8} side={DoubleSide} />
                  ) : (
                    <meshPhysicalMaterial
                      color={lapelHex}
                      normalMap={weave}
                      normalScale={normalScale}
                      roughness={0.6}
                      sheen={0.9}
                      sheenRoughness={0.35}
                      side={DoubleSide}
                    />
                  )}
                </mesh>
              ))}
              {geometry.pocketFlaps.map((flap) => (
                <mesh key={flap.uuid} geometry={flap}>
                  <meshPhysicalMaterial {...clothProps} side={DoubleSide} />
                </mesh>
              ))}
              {geometry.frontEdges.map((edge) => (
                <mesh key={edge.uuid} geometry={edge}>
                  <meshStandardMaterial color={edgeHex(clothHex)} roughness={0.9} />
                </mesh>
              ))}
              {geometry.buttons.map((placement) => (
                <mesh key={placement.position.join()} geometry={geometry.button} position={[...placement.position]}>
                  <meshStandardMaterial color={button.color} roughness={button.roughness} metalness={button.metalness} />
                </mesh>
              ))}
            </>
          ) : null}

          {geometry.sleeves.map((sleeve) => (
            <group key={sleeve.position.join()} position={[...sleeve.position]} rotation={[...sleeve.rotation]}>
              <mesh geometry={geometry.shoulder}>
                <meshPhysicalMaterial {...clothProps} />
              </mesh>
              <mesh geometry={geometry.sleeve}>
                <meshPhysicalMaterial {...clothProps} />
              </mesh>
              {design.shirt ? (
                <mesh geometry={geometry.cuff}>
                  <meshStandardMaterial color={SHIRT_HEX} roughness={0.7} />
                </mesh>
              ) : null}
            </group>
          ))}
        </group>
      ) : (
        <primitive object={model} />
      )}
    </group>
  );
}

const CONTROL_BUTTON =
  'bg-background/85 text-foreground hover:bg-background focus-visible:ring-ring flex size-11 shrink-0 items-center justify-center rounded-full shadow-sm backdrop-blur-md transition-colors focus-visible:ring-2 focus-visible:outline-none';

/**
 * Illustrative 3D suit jacket for the PDP gallery (docs/canonical/business/product-3d-viewer.md), built in
 * code by `vestGeometry` and recoloured per the selected Color. Only ever mounted through the
 * `next/dynamic({ ssr: false })` wrapper in `ProductGallery`; never import this (or `three`/`@react-three/*`)
 * from a shared route/layout above the PDP — see docs/canonical/architecture/README.md#3d-trong-storefront.
 *
 * No auto-rotation (the canonical doc): the jacket turns by a horizontal drag, the arrow keys on the
 * slider, or the two rotate buttons. The drag surface keeps `touch-action: pan-y`, so a vertical swipe
 * over the canvas still scrolls the page on phones.
 *
 * The shaping light is a fixed rig rather than drei's `<Environment preset>`, which fetches an HDR from
 * the pmndrs CDN at runtime: the storefront ships a service worker and an offline route.
 */
export default function ProductViewer3D({ color, design, fabricImageUrl }: ProductViewer3DProps): React.JSX.Element {
  const t = useTranslations('product.detail.gallery');
  const rotation = useRef<RotationTarget>({ radians: INITIAL_ANGLE });
  const drag = useRef<{ pointerId: number; lastX: number } | null>(null);
  const [angle, setAngle] = useState(toDegrees(INITIAL_ANGLE));
  const [isHintVisible, setIsHintVisible] = useState(true);

  const turnBy = (radians: number): void => {
    rotation.current.radians += radians;
    setAngle(toDegrees(rotation.current.radians));
  };

  const showView = (radians: number): void => {
    rotation.current.radians = nearestTurn(rotation.current.radians, radians);
    setAngle(toDegrees(rotation.current.radians));
  };
  const currentView: ViewId | null = VIEWS.find((view) => toDegrees(view.radians) === angle)?.id ?? null;

  const handlePointerDown = (event: React.PointerEvent<HTMLDivElement>): void => {
    drag.current = { pointerId: event.pointerId, lastX: event.clientX };
  };

  const handlePointerMove = (event: React.PointerEvent<HTMLDivElement>): void => {
    const active = drag.current;
    if (active?.pointerId !== event.pointerId) return;
    const deltaX = event.clientX - active.lastX;
    active.lastX = event.clientX;
    rotation.current.radians += deltaX * DRAG_RADIANS_PER_PX;
    if (deltaX !== 0) setIsHintVisible(false);
  };

  const endDrag = (): void => {
    if (drag.current === null) return;
    drag.current = null;
    setAngle(toDegrees(rotation.current.radians));
  };

  const handleKeyDown = (event: React.KeyboardEvent<HTMLDivElement>): void => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    // Không để khung gallery bên ngoài hiểu phím mũi tên là đổi ảnh.
    event.stopPropagation();
    turnBy(event.key === 'ArrowRight' ? KEY_STEP : -KEY_STEP);
  };

  return (
    <div className="bg-muted relative size-full" data-testid="product-viewer-3d">
      <div
        role="slider"
        tabIndex={0}
        aria-label={t('rotateModel')}
        aria-valuemin={0}
        aria-valuemax={359}
        aria-valuenow={angle}
        aria-valuetext={t('angle', { degrees: angle })}
        onKeyDown={handleKeyDown}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
        onPointerLeave={endDrag}
        className="focus-visible:ring-ring absolute inset-0 cursor-grab touch-pan-y select-none focus-visible:ring-2 focus-visible:outline-none focus-visible:ring-inset active:cursor-grabbing"
      >
        <Canvas
          dpr={[1, 2]}
          camera={{ position: [0, 0.05, 4.6], fov: 30 }}
          onCreated={({ gl }) => {
            gl.toneMapping = NeutralToneMapping;
            // Chế độ xem lót trong cắt mặt trước bằng clipping plane cục bộ.
            gl.localClippingEnabled = true;
          }}
        >
          {/* Studio dựng ngay trong code (không tải HDR từ mạng): hộp đèn mềm trên đầu, hai bên và phía sau. */}
          <Environment resolution={256} frames={1}>
            <Lightformer form="rect" intensity={2.2} position={[0, 4, 2]} rotation-x={Math.PI / 2} scale={[6, 3, 1]} />
            <Lightformer form="rect" intensity={1.4} position={[-4, 1, 1]} rotation-y={Math.PI / 2} scale={[4, 3, 1]} />
            <Lightformer form="rect" intensity={0.9} position={[4, 1, 1]} rotation-y={-Math.PI / 2} scale={[4, 3, 1]} />
            <Lightformer form="ring" intensity={1.2} position={[0, 1.5, -4]} scale={3} />
          </Environment>
          <hemisphereLight args={['#ffffff', '#8a8a8a', 0.5]} />
          <directionalLight position={[2.5, 3, 3]} intensity={1.6} />
          <directionalLight position={[-3, 1, 2]} intensity={0.7} />
          {/* Rim light so a dark jacket still separates from the background. */}
          <directionalLight position={[0, 2, -3]} intensity={1.1} />

          <Vest clothHex={color ?? DEFAULT_CLOTH_HEX} design={design} fabricImageUrl={fabricImageUrl} rotation={rotation} />
          <ContactShadows position={[0, -1.02, 0]} opacity={0.35} scale={3} blur={2.4} far={1.6} />
        </Canvas>
      </div>

      <div
        role="group"
        aria-label={t('viewsLabel')}
        className="bg-background/85 absolute top-3 right-3 flex gap-0.5 rounded-full p-1 shadow-sm backdrop-blur-md"
      >
        {VIEWS.map((view) => (
          <button
            key={view.id}
            type="button"
            aria-pressed={currentView === view.id}
            onClick={() => {
              showView(view.radians);
            }}
            className="text-muted-foreground hover:text-foreground aria-pressed:bg-foreground aria-pressed:text-background focus-visible:ring-ring min-h-9 rounded-full px-3 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:outline-none"
          >
            {t(`views.${view.id}`)}
          </button>
        ))}
      </div>

      <div className="pointer-events-none absolute inset-x-3 bottom-3 flex items-end justify-between gap-2 [&_button]:pointer-events-auto">
        <button
          type="button"
          onClick={() => {
            turnBy(-KEY_STEP);
          }}
          aria-label={t('rotateLeft')}
          className={CONTROL_BUTTON}
        >
          <RotateCcw aria-hidden="true" className="size-4" />
        </button>

        <div className="flex min-w-0 flex-col items-center gap-1.5 text-center">
          {isHintVisible ? (
            <span className="bg-foreground text-background flex items-center gap-1.5 rounded-full py-1 pr-1 pl-3 text-xs font-medium shadow-sm">
              <Hand aria-hidden="true" className="size-3.5" />
              {t('dragToRotate')}
              <button
                type="button"
                onClick={() => {
                  setIsHintVisible(false);
                }}
                aria-label={t('dismissHint')}
                className="hover:bg-background/20 focus-visible:ring-background flex size-6 items-center justify-center rounded-full focus-visible:ring-2 focus-visible:outline-none"
              >
                <X aria-hidden="true" className="size-3.5" />
              </button>
            </span>
          ) : null}
          <span className={cn('bg-background/85 text-muted-foreground rounded-full px-2.5 py-1 text-xs leading-tight backdrop-blur-md')}>
            {t('illustrativeModel')}
          </span>
        </div>

        <button
          type="button"
          onClick={() => {
            turnBy(KEY_STEP);
          }}
          aria-label={t('rotateRight')}
          className={CONTROL_BUTTON}
        >
          <RotateCw aria-hidden="true" className="size-4" />
        </button>
      </div>
    </div>
  );
}
