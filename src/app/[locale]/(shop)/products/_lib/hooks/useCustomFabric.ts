'use client';

import { useEffect, useState } from 'react';

export const CUSTOM_FABRIC_TYPES = ['image/jpeg', 'image/png', 'image/webp'] as const;
/** Large photos only slow the GPU upload down; a fabric tile needs far less. */
export const CUSTOM_FABRIC_MAX_BYTES = 8 * 1024 * 1024;

export interface CustomFabric {
  /** Object URL of the shopper's own image: it stays in this browser and is never uploaded. */
  readonly url: string;
  readonly name: string;
}

export type CustomFabricError = 'type' | 'size';

export interface CustomFabricControls {
  readonly fabric: CustomFabric | null;
  readonly error: CustomFabricError | null;
  readonly chooseFabric: (file: File) => void;
  readonly clearFabric: () => void;
}

function isAcceptedType(type: string): boolean {
  return CUSTOM_FABRIC_TYPES.some((accepted) => accepted === type);
}

/**
 * A fabric photo the shopper picks to preview on the 3D jacket. Kept in memory only (not in the URL,
 * so it cannot be shared and does not survive a reload); the object URL is revoked when replaced,
 * cleared or when the page unmounts.
 */
export function useCustomFabric(): CustomFabricControls {
  const [fabric, setFabric] = useState<CustomFabric | null>(null);
  const [error, setError] = useState<CustomFabricError | null>(null);

  useEffect(
    () => () => {
      if (fabric !== null) URL.revokeObjectURL(fabric.url);
    },
    [fabric],
  );

  return {
    fabric,
    error,
    chooseFabric: (file) => {
      if (!isAcceptedType(file.type)) {
        setError('type');
        return;
      }
      if (file.size > CUSTOM_FABRIC_MAX_BYTES) {
        setError('size');
        return;
      }
      setError(null);
      setFabric({ url: URL.createObjectURL(file), name: file.name });
    },
    clearFabric: () => {
      setError(null);
      setFabric(null);
    },
  };
}
