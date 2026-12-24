'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import { deleteAddress } from '@/app/[locale]/(shop)/(protected)/account/_lib/api/address';
import { addressKeys } from '@/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/addressKeys';
import { useApiMutation } from '@/shared/queries/useApiMutation';

export const useDeleteAddress = () => {
  const qc = useQueryClient();
  const t = useTranslations('address.mutations');
  return useApiMutation({
    mutationFn: async (id: string) => deleteAddress(id),
    successMessage: t('deleted'),
    errorFallback: t('deleteFailed'),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: addressKeys.list() });
    },
  });
};
