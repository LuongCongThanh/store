import { describe, expect, it } from 'vitest';

import { canCancelOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/order-transitions';

describe('canCancelOrder', () => {
  it.each(['PENDING', 'PROCESSING'] as const)('allows cancel from %s', (status) => {
    expect(canCancelOrder({ status })).toBe(true);
  });

  it.each(['PACKED', 'SHIPPED', 'DELIVERED', 'CANCELLED'] as const)('refuses cancel from %s', (status) => {
    expect(canCancelOrder({ status })).toBe(false);
  });
});
