import { Box3, BoxGeometry, Group, Mesh, MeshStandardMaterial } from 'three';
import { describe, expect, it } from 'vitest';

import type { VestModelMaterials } from '@/app/[locale]/(shop)/products/_lib/components/detail/vestModel';
import {
  applyVestMaterials,
  fitModelToViewer,
  VEST_MESH_NAMES,
  VIEWER_JACKET_HEIGHT,
  vestMeshRole,
} from '@/app/[locale]/(shop)/products/_lib/components/detail/vestModel';

function named<T extends Mesh | Group>(object: T, name: string): T {
  object.name = name;
  return object;
}

function mesh(name: string): Mesh {
  return named(new Mesh(new BoxGeometry(1, 1, 1), new MeshStandardMaterial()), name);
}

function materials(): VestModelMaterials {
  return {
    body: new MeshStandardMaterial({ name: 'body' }),
    sleeves: new MeshStandardMaterial({ name: 'sleeves' }),
    lapel: new MeshStandardMaterial({ name: 'lapel' }),
    lining: new MeshStandardMaterial({ name: 'lining' }),
    buttons: new MeshStandardMaterial({ name: 'buttons' }),
    shirt: new MeshStandardMaterial({ name: 'shirt' }),
  };
}

/** A model shaped like the brief: every jacket mesh, a mannequin and a multi-primitive body. */
function briefModel(): Group {
  const root = new Group();
  const body = named(new Group(), VEST_MESH_NAMES.body);
  body.add(new Mesh(new BoxGeometry(), new MeshStandardMaterial()), new Mesh(new BoxGeometry(), new MeshStandardMaterial()));
  root.add(
    body,
    mesh(VEST_MESH_NAMES.sleeves),
    mesh(VEST_MESH_NAMES.lapel),
    mesh(VEST_MESH_NAMES.lining),
    mesh(VEST_MESH_NAMES.buttons),
    mesh(VEST_MESH_NAMES.shirt),
    mesh('mannequin'),
  );
  return root;
}

function materialNameOf(root: Group, name: string): string {
  const object = root.getObjectByName(name);
  if (!(object instanceof Mesh) || !(object.material instanceof MeshStandardMaterial)) throw new Error(`no mesh ${name}`);
  return object.material.name;
}

describe('vestMeshRole', () => {
  it('finds the role on the mesh or on the group a multi-primitive mesh loads as', () => {
    const root = briefModel();
    const primitive = root.getObjectByName(VEST_MESH_NAMES.body)?.children[0];

    expect(primitive && vestMeshRole(primitive)).toBe('body');
    expect(vestMeshRole(root.getObjectByName(VEST_MESH_NAMES.lining) ?? root)).toBe('lining');
    expect(vestMeshRole(root.getObjectByName('mannequin') ?? root)).toBeNull();
  });
});

describe('applyVestMaterials', () => {
  it('puts each design material on the meshes the brief names', () => {
    const root = briefModel();

    applyVestMaterials(root, materials(), { hasShirt: true, isInteriorShown: false });

    expect(materialNameOf(root, VEST_MESH_NAMES.sleeves)).toBe('sleeves');
    expect(materialNameOf(root, VEST_MESH_NAMES.lapel)).toBe('lapel');
    expect(materialNameOf(root, VEST_MESH_NAMES.lining)).toBe('lining');
    expect(materialNameOf(root, VEST_MESH_NAMES.buttons)).toBe('buttons');
    const body = root.getObjectByName(VEST_MESH_NAMES.body);
    expect(
      body?.children.map((child) => (child instanceof Mesh && child.material instanceof MeshStandardMaterial ? child.material.name : '')),
    ).toEqual(['body', 'body']);
  });

  it('leaves meshes outside the brief with their own material', () => {
    const root = briefModel();

    applyVestMaterials(root, materials(), { hasShirt: true, isInteriorShown: false });

    expect(materialNameOf(root, 'mannequin')).toBe('');
  });

  it('shows the shirt only when the design asks for it', () => {
    const root = briefModel();
    const shirt = root.getObjectByName(VEST_MESH_NAMES.shirt);

    applyVestMaterials(root, materials(), { hasShirt: false, isInteriorShown: false });
    expect(shirt?.visible).toBe(false);

    applyVestMaterials(root, materials(), { hasShirt: true, isInteriorShown: false });
    expect(shirt?.visible).toBe(true);
  });

  it('hides the lapel and buttons in front of the lining while the interior is shown', () => {
    const root = briefModel();

    applyVestMaterials(root, materials(), { hasShirt: false, isInteriorShown: true });

    expect(root.getObjectByName(VEST_MESH_NAMES.lapel)?.visible).toBe(false);
    expect(root.getObjectByName(VEST_MESH_NAMES.buttons)?.visible).toBe(false);
    expect(root.getObjectByName(VEST_MESH_NAMES.lining)?.visible).toBe(true);
    expect(root.getObjectByName(VEST_MESH_NAMES.sleeves)?.visible).toBe(true);
  });
});

describe('fitModelToViewer', () => {
  it('scales a floor-origin model in metres to the viewer height and centres it', () => {
    const root = new Group();
    const jacket = new Mesh(new BoxGeometry(0.5, 0.8, 0.3));
    jacket.position.set(0, 1.3, 0);
    root.add(jacket);

    fitModelToViewer(root);

    const box = new Box3().setFromObject(root);
    expect(box.max.y - box.min.y).toBeCloseTo(VIEWER_JACKET_HEIGHT);
    expect((box.max.y + box.min.y) / 2).toBeCloseTo(0);
    expect((box.max.x + box.min.x) / 2).toBeCloseTo(0);
  });
});
