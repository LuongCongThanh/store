'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import { cancelOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';
import { orderKeys } from '@/app/[locale]/(shop)/products/_lib/queries/orderKeys';
import { useApiMutation } from '@/shared/queries/useApiMutation';

export const useCancelOrder = (id: string) => {
  const qc = useQueryClient();
  const t = useTranslations('order.mutations');
  return useApiMutation({
    mutationFn: async () => cancelOrder(id),
    successMessage: t('cancelled'),
    errorFallback: t('cancelFailed'),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: orderKeys.detail(id) });
      await qc.invalidateQueries({ queryKey: orderKeys.list() });
    },
  });
};
