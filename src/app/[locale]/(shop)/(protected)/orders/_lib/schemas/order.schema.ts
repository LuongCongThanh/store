import { z } from 'zod';

/**
 * MVP COD-only order state machine (glossary.md — Cart & Order):
 *
 *   PENDING → PROCESSING → PACKED → SHIPPED → DELIVERED
 *   PENDING/PROCESSING → CANCELLED (nhánh riêng, chỉ từ 2 trạng thái này)
 */
export const OrderStatusSchema = z.enum(['PENDING', 'PROCESSING', 'PACKED', 'SHIPPED', 'DELIVERED', 'CANCELLED']);

/** MVP is COD-only, no payment gateway step (historical COD-only mock decision). */
export const OrderPaymentMethodSchema = z.enum(['cod']);
export const OrderPaymentStatusSchema = z.enum(['pending', 'paid', 'failed', 'refunded']);

export const OrderItemSchema = z.object({
  id: z.number(),
  product_name: z.string(),
  variant_name: z.string(),
  image: z.string(),
  price: z.number(),
  quantity: z.number(),
  subtotal: z.number(),
  /** The SKU this line was snapshotted from at Place Order time — `undefined` for orders placed before
   * this field existed (a real backend would have the same gap for its own pre-migration history).
   * Lets Admin (issue #19) check "is this Product/SKU referenced by an Order?" before allowing a
   * hard-delete, without turning the snapshot into a live reference (glossary.md — OrderItem). */
  skuId: z.string().optional(),
});

export const OrderSchema = z.object({
  id: z.number(),
  code: z.string(),
  status: OrderStatusSchema,
  payment_method: OrderPaymentMethodSchema,
  payment_status: OrderPaymentStatusSchema,
  items: z.array(OrderItemSchema),
  subtotal: z.number(),
  shipping_fee: z.number(),
  total: z.number(),
  address: z.string(),
  note: z.string(),
  created_at: z.string(),
  updated_at: z.string(),
  /** Set the moment `status` transitions to DELIVERED; `null` before then. */
  delivered_at: z.string().nullable(),
});

export const OrderListSchema = z.array(OrderSchema);

export const CreateOrderPayloadSchema = z.object({
  fullName: z.string(),
  phoneNumber: z.string(),
  address: z.string(),
  city: z.string(),
  district: z.string(),
  ward: z.string(),
  shippingMethod: z.enum(['standard', 'express']),
  paymentMethod: OrderPaymentMethodSchema,
  note: z.string().optional(),
  voucherCode: z.string().optional(),
  items: z.array(z.object({ variantId: z.string(), quantity: z.number() })),
  /** The Reservation created when Checkout started (glossary.md — Reservation) — the backend commits *this* reservation's stock, it doesn't re-derive from `items`. */
  reservationId: z.string(),
  /** Idempotency key: the same key retried (double-click, reload, network retry) replays the original order instead of creating a duplicate. */
  requestKey: z.string(),
});

export type OrderStatus = z.infer<typeof OrderStatusSchema>;
export type OrderPaymentMethod = z.infer<typeof OrderPaymentMethodSchema>;
export type OrderPaymentStatus = z.infer<typeof OrderPaymentStatusSchema>;
export type OrderItem = z.infer<typeof OrderItemSchema>;
export type Order = z.infer<typeof OrderSchema>;
export type CreateOrderPayload = z.infer<typeof CreateOrderPayloadSchema>;
