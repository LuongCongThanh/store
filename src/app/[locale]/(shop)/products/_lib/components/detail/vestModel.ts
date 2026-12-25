import type { Material, Object3D } from 'three';
import { Box3, Mesh, Vector3 } from 'three';

import type { VestFit, VestStyle } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';

/**
 * Where the made-to-order jacket model of one Kiểu vest × Phom goes once the modeller delivers it,
 * named as the asset brief names it (`jacket-<style>-<fit>.glb`, ticket 74). Until a file exists the
 * viewer keeps the code-built jacket for that shape.
 */
export function vestModelUrl(style: VestStyle, fit: VestFit): string {
  return `/models/jacket-${style}-${fit}.glb`;
}

/** Mesh names fixed by the asset brief; the fabric swap finds meshes by these names. */
export const VEST_MESH_NAMES = {
  body: 'jacket_body',
  sleeves: 'jacket_sleeves',
  lapel: 'jacket_lapel',
  lining: 'jacket_lining',
  buttons: 'jacket_buttons',
  shirt: 'shirt',
} as const;

export type VestMeshRole = keyof typeof VEST_MESH_NAMES;

const ROLE_BY_NAME = new Map<string, VestMeshRole>(Object.entries(VEST_MESH_NAMES).map(([role, name]) => [name, role as VestMeshRole]));

/**
 * The materials the design drives. `body` and `sleeves` carry the same cloth but stay separate, so
 * the interior view can cut the body open and leave the sleeves whole; `lapel` is the body cloth
 * unless the lapel contrasts.
 */
export interface VestModelMaterials {
  readonly body: Material;
  readonly sleeves: Material;
  readonly lapel: Material;
  readonly lining: Material;
  readonly buttons: Material;
  readonly shirt: Material;
}

export interface VestModelOptions {
  readonly hasShirt: boolean;
  /** The front is cut away to show the lining, so the lapel and buttons in front of it are hidden. */
  readonly isInteriorShown: boolean;
}

/**
 * The brief's role of a mesh. A glTF mesh with several primitives loads as a group named after the
 * mesh with unnamed child meshes, so the name is looked up on the mesh and then on its ancestors.
 */
export function vestMeshRole(object: Object3D): VestMeshRole | null {
  for (let node: Object3D | null = object; node !== null; node = node.parent) {
    const role = ROLE_BY_NAME.get(node.name);
    if (role !== undefined) return role;
  }
  return null;
}

function materialFor(role: VestMeshRole, materials: VestModelMaterials): Material {
  switch (role) {
    case 'body':
      return materials.body;
    case 'sleeves':
      return materials.sleeves;
    case 'lapel':
      return materials.lapel;
    case 'lining':
      return materials.lining;
    case 'buttons':
      return materials.buttons;
    case 'shirt':
      return materials.shirt;
  }
}

/**
 * Puts the design's materials on the model's named meshes; shows the shirt only when asked and hides
 * the lapel and buttons while the interior is shown.
 * Meshes outside the brief's names keep the model's own material, so a mannequin or shoes in the
 * same file are left alone.
 */
export function applyVestMaterials(root: Object3D, materials: VestModelMaterials, { hasShirt, isInteriorShown }: VestModelOptions): void {
  root.traverse((object) => {
    if (!(object instanceof Mesh)) return;
    const role = vestMeshRole(object);
    if (role === null) return;
    object.material = materialFor(role, materials);
    object.visible = isVisible(role, hasShirt, isInteriorShown);
  });
}

function isVisible(role: VestMeshRole, hasShirt: boolean, isInteriorShown: boolean): boolean {
  if (role === 'shirt') return hasShirt;
  if (role === 'lapel' || role === 'buttons') return !isInteriorShown;
  return true;
}

/** Height the code-built jacket takes in the viewer, so the camera and shadow fit either one. */
export const VIEWER_JACKET_HEIGHT = 1.9;

/**
 * The brief's model is in metres with its origin on the floor; the viewer frames a jacket about
 * `VIEWER_JACKET_HEIGHT` tall centred on the origin. Scales and moves the root so it fits.
 */
export function fitModelToViewer(root: Object3D): void {
  root.updateMatrixWorld(true);
  const box = new Box3().setFromObject(root);
  if (box.isEmpty()) return;
  const size = box.getSize(new Vector3());
  if (size.y <= 0) return;
  const scale = VIEWER_JACKET_HEIGHT / size.y;
  const center = box.getCenter(new Vector3());
  root.scale.multiplyScalar(scale);
  root.position.sub(center.multiplyScalar(scale));
  root.updateMatrixWorld(true);
}
