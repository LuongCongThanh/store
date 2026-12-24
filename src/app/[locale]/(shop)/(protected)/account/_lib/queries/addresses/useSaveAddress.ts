'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import { createAddress, updateAddress } from '@/app/[locale]/(shop)/(protected)/account/_lib/api/address';
import { addressKeys } from '@/app/[locale]/(shop)/(protected)/account/_lib/queries/addresses/addressKeys';
import type { AddressInput } from '@/app/[locale]/(shop)/(protected)/account/_lib/schemas/addresses/address-contract.schema';
import { useApiMutation } from '@/shared/queries/useApiMutation';

/** Create when `id` is absent, update otherwise — one mutation for the add/edit form. */
export const useSaveAddress = () => {
  const qc = useQueryClient();
  const t = useTranslations('address.mutations');
  return useApiMutation({
    mutationFn: async ({ id, data }: { id?: string; data: AddressInput }) => (id === undefined ? createAddress(data) : updateAddress(id, data)),
    successMessage: (_result, variables) => (variables.id === undefined ? t('created') : t('updated')),
    errorFallback: t('saveFailed'),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: addressKeys.list() });
    },
  });
};
