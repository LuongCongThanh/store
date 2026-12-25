'use client';

import { useSearchParams } from 'next/navigation';

import type { VestDesign } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { DEFAULT_VEST_DESIGN, parseVestDesign, withVestDesign } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';

export interface VestDesignControls {
  readonly design: VestDesign;
  readonly updateDesign: (patch: Partial<VestDesign>) => void;
  readonly resetDesign: () => void;
}

/** Replaces the URL in place: Next.js syncs `useSearchParams`, and no server render runs per keystroke. */
function replaceDesignInUrl(design: VestDesign): void {
  const params = withVestDesign(window.location.search, design).toString();
  const url = params === '' ? window.location.pathname : `${window.location.pathname}?${params}`;
  // Truyền null: state có `__NA` thì Next coi là lệnh nội bộ và không đồng bộ useSearchParams; với null nó tự chép state của router.
  window.history.replaceState(null, '', url);
}

/**
 * The PDP jacket design, read from and written to the URL so the design survives a reload and travels
 * with a shared link. The gallery and the designer panel both call it; the URL is the one source of truth.
 */
export function useVestDesign(): VestDesignControls {
  const design = parseVestDesign(useSearchParams());

  return {
    design,
    updateDesign: (patch) => {
      replaceDesignInUrl({ ...parseVestDesign(new URLSearchParams(window.location.search)), ...patch });
    },
    resetDesign: () => {
      replaceDesignInUrl(DEFAULT_VEST_DESIGN);
    },
  };
}
