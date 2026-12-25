import { act, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { CUSTOM_FABRIC_MAX_BYTES, useCustomFabric } from '@/app/[locale]/(shop)/products/_lib/hooks/useCustomFabric';

function fileOf(type: string, bytes = 10): File {
  return new File([new Uint8Array(bytes)], 'vai.jpg', { type });
}

describe('useCustomFabric', () => {
  beforeEach(() => {
    let next = 0;
    vi.spyOn(URL, 'createObjectURL').mockImplementation(() => {
      next += 1;
      return `blob:fabric-${String(next)}`;
    });
    vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => undefined);
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('keeps an accepted image as a local object URL', () => {
    const { result } = renderHook(() => useCustomFabric());

    act(() => {
      result.current.chooseFabric(fileOf('image/png'));
    });

    expect(result.current.fabric).toEqual({ url: 'blob:fabric-1', name: 'vai.jpg' });
    expect(result.current.error).toBeNull();
  });

  it.each([
    ['type', fileOf('image/gif')],
    ['size', fileOf('image/jpeg', CUSTOM_FABRIC_MAX_BYTES + 1)],
  ] as const)('rejects a file with the wrong %s', (error, file) => {
    const { result } = renderHook(() => useCustomFabric());

    act(() => {
      result.current.chooseFabric(file);
    });

    expect(result.current.fabric).toBeNull();
    expect(result.current.error).toBe(error);
  });

  it('revokes the previous URL when the image is replaced, cleared or the page unmounts', () => {
    const { result, unmount } = renderHook(() => useCustomFabric());

    act(() => {
      result.current.chooseFabric(fileOf('image/jpeg'));
    });
    act(() => {
      result.current.chooseFabric(fileOf('image/jpeg'));
    });
    expect(URL.revokeObjectURL).toHaveBeenCalledWith('blob:fabric-1');

    act(() => {
      result.current.clearFabric();
    });
    expect(URL.revokeObjectURL).toHaveBeenCalledWith('blob:fabric-2');

    act(() => {
      result.current.chooseFabric(fileOf('image/jpeg'));
    });
    unmount();
    expect(URL.revokeObjectURL).toHaveBeenCalledWith('blob:fabric-3');
  });
});
