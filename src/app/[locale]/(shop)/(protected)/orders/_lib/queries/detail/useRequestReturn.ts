'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import { requestReturn } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';
import { orderKeys } from '@/app/[locale]/(shop)/products/_lib/queries/orderKeys';
import { useApiMutation } from '@/shared/queries/useApiMutation';

export const useRequestReturn = (id: string) => {
  const qc = useQueryClient();
  const t = useTranslations('order.mutations');
  return useApiMutation({
    mutationFn: async () => requestReturn(id),
    successMessage: t('returnRequested'),
    errorFallback: t('returnRequestFailed'),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: orderKeys.detail(id) });
      await qc.invalidateQueries({ queryKey: orderKeys.list() });
    },
  });
};
