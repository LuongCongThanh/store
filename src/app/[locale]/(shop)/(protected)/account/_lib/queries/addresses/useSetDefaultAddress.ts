'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import { setDefaultAddress } from '@/app/[locale]/(shop)/(protected)/account/_lib/api/address';
import { addressKeys } from '@/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/addressKeys';
import { useApiMutation } from '@/shared/queries/useApiMutation';

export const useSetDefaultAddress = () => {
  const qc = useQueryClient();
  const t = useTranslations('address.mutations');
  return useApiMutation({
    mutationFn: async (id: string) => setDefaultAddress(id),
    successMessage: t('defaultSet'),
    errorFallback: t('setDefaultFailed'),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: addressKeys.list() });
    },
  });
};
