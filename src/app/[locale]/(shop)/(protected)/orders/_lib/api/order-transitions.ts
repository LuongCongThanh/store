/**
 * The Cart & Order state machine's transition rules (glossary.md — Cart & Order):
 *
 *   PENDING → PROCESSING → PACKED → SHIPPED → DELIVERED
 *   PENDING/PROCESSING → CANCELLED (nhánh riêng, chỉ từ 2 trạng thái này)
 *
 * Shared by the mock server — the source of truth, `mocks/order-fixtures.ts` — and the storefront UI's
 * button gating, views import these rules from this module. The two used to re-derive the same rule
 * independently, connected only by a "Mirrors ..." comment; a rule change (e.g. a new carve-out) had to
 * be made and tested in both places, with nothing enforcing they stayed in sync.
 */
import type { StorefrontOrderStatus } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';

/** CANCELLED is only valid from PENDING/PROCESSING. */
export function canCancelOrder(order: { readonly status: StorefrontOrderStatus }): boolean {
  return order.status === 'PENDING' || order.status === 'PROCESSING';
}

/**
 * Admin's status-update button (issue #22) — one forward step at a time along the happy path, plus the
 * CANCELLED branch from PENDING/PROCESSING. Shared by the mock server and by the Admin UI's button
 * gating, same single-source-of-truth intent as `canCancelOrder` above.
 */
const ADMIN_STATUS_TRANSITIONS: Record<StorefrontOrderStatus, readonly StorefrontOrderStatus[]> = {
  PENDING: ['PROCESSING', 'CANCELLED'],
  PROCESSING: ['PACKED', 'CANCELLED'],
  PACKED: ['SHIPPED'],
  SHIPPED: ['DELIVERED'],
  DELIVERED: [],
  CANCELLED: [],
};

export function canAdminTransition(from: StorefrontOrderStatus, to: StorefrontOrderStatus): boolean {
  return ADMIN_STATUS_TRANSITIONS[from].includes(to);
}

export function adminTransitionsFrom(status: StorefrontOrderStatus): readonly StorefrontOrderStatus[] {
  return ADMIN_STATUS_TRANSITIONS[status];
}
