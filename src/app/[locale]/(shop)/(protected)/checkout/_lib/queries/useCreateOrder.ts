'use client';

import { useRef } from 'react';
import { useRouter } from 'next/navigation';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import type { CheckoutInput } from '@/app/[locale]/(shop)/(protected)/checkout/_lib/schemas/checkout.schema';
import { createOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';
import { useCart } from '@/app/[locale]/(shop)/cart/_lib/hooks/useCart';
import { orderKeys } from '@/app/[locale]/(shop)/products/_lib/queries/orderKeys';
import { useApiMutation } from '@/shared/queries/useApiMutation';

/**
 * `reservationId` ties Place Order to the Reservation created when Checkout started; `requestKey` is
 * generated once and reused across retries of the *same* submission (double-click, reload, network
 * retry), so the mock backend can replay the original order instead of creating a duplicate (issue #16
 * — idempotent Place Order).
 */
export const useCreateOrder = (locale: string, reservationId: string | null) => {
  const qc = useQueryClient();
  const router = useRouter();
  const t = useTranslations('checkout.mutations');
  const { items, clearCart } = useCart();
  // Generated fresh every render, but only the first one sticks — the ref keeps the same key across
  // re-renders and retries of this hook instance.
  const requestKeyRef = useRef(crypto.randomUUID());

  return useApiMutation({
    mutationFn: async (data: CheckoutInput) => {
      if (reservationId === null) {
        throw new Error(t('reservationMissing'));
      }
      return createOrder({
        ...data,
        items: items.map((i) => ({ variantId: i.skuId, quantity: i.quantity })),
        reservationId,
        requestKey: requestKeyRef.current,
      });
    },
    successMessage: t('orderPlaced'),
    errorFallback: t('placeOrderFailed'),
    onSuccess: async (order) => {
      clearCart();
      await qc.invalidateQueries({ queryKey: orderKeys.list() });
      router.push(`/${locale}/checkout/success?orderId=${String(order.id)}`);
    },
  });
};
