'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useTranslations } from 'next-intl';

import { updateProfile } from '@/app/[locale]/(shop)/(protected)/account/_lib/api/profile';
import type { Profile } from '@/shared/api/schemas/profile.schema';
import { useApiMutation } from '@/shared/queries/useApiMutation';

const profileKey = ['profile'] as const;

export const useUpdateProfile = () => {
  const qc = useQueryClient();
  const t = useTranslations('profile.mutations');
  return useApiMutation({
    mutationFn: async (data: Partial<Profile>) => updateProfile(data),
    successMessage: t('updated'),
    errorFallback: t('updateFailed'),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: profileKey });
    },
  });
};
