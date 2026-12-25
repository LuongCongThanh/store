'use client';

import { useSyncExternalStore } from 'react';

// Khả năng WebGL2 không đổi trong một phiên, nên thăm dò một lần rồi giữ kết quả.
let cachedSupport: boolean | undefined;

/**
 * Probe for a real WebGL2 context rather than trusting `'WebGL2RenderingContext' in window`: a
 * blocklisted driver still has the constructor while `getContext` returns `null`.
 */
function probeWebGL2(): boolean {
  if (cachedSupport !== undefined) return cachedSupport;
  const probe = document.createElement('canvas');
  try {
    cachedSupport = probe.getContext('webgl2') !== null;
  } catch {
    cachedSupport = false;
  } finally {
    probe.width = 0;
    probe.height = 0;
  }
  return cachedSupport;
}

function subscribeToNothing(): () => void {
  return () => undefined;
}

/** `false` on the server and on browsers without WebGL2: the PDP then offers photos only, no "Xem 3D". */
export function useSupportsWebGL2(): boolean {
  return useSyncExternalStore(subscribeToNothing, probeWebGL2, () => false);
}
