'use client';

import { useId } from 'react';

import { ImageUp, X } from 'lucide-react';
import { useTranslations } from 'next-intl';

import type { CustomFabricControls } from '@/app/[locale]/(shop)/products/_lib/hooks/useCustomFabric';
import { CUSTOM_FABRIC_MAX_BYTES, CUSTOM_FABRIC_TYPES } from '@/app/[locale]/(shop)/products/_lib/hooks/useCustomFabric';
import { Button } from '@/shared/components/Button';

/**
 * Lets the shopper try a photo of their own fabric on the 3D jacket. The file is read in the browser
 * only; the help text says so, because "upload" usually means sending a file somewhere.
 */
export function CustomFabricPicker({ fabric, error, chooseFabric, clearFabric }: CustomFabricControls): React.JSX.Element {
  const t = useTranslations('product.detail.designer.customFabric');
  const inputId = useId();
  const helpId = useId();
  const errorId = useId();

  const handleChange = (event: React.ChangeEvent<HTMLInputElement>): void => {
    const file = event.target.files?.[0];
    if (file !== undefined) chooseFabric(file);
    // Cho phép chọn lại đúng tệp vừa bỏ.
    event.target.value = '';
  };

  return (
    <div className="space-y-2">
      {fabric === null ? (
        <label
          htmlFor={inputId}
          className="border-input text-muted-foreground hover:border-foreground hover:text-foreground has-[:focus-visible]:ring-ring flex min-h-20 w-full max-w-xs cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border border-dashed p-3 text-center text-xs transition-colors has-[:focus-visible]:ring-2"
        >
          <ImageUp aria-hidden="true" className="size-5" />
          <span className="text-foreground text-sm font-medium">{t('choose')}</span>
          <span>{t('formats')}</span>
          <input
            id={inputId}
            type="file"
            accept={CUSTOM_FABRIC_TYPES.join(',')}
            onChange={handleChange}
            aria-describedby={error === null ? helpId : `${errorId} ${helpId}`}
            aria-invalid={error !== null}
            className="sr-only"
          />
        </label>
      ) : (
        <div className="flex max-w-xs items-center gap-3 rounded-lg border p-2">
          {/* eslint-disable-next-line @next/next/no-img-element -- object URL cục bộ, không qua image optimizer */}
          <img src={fabric.url} alt="" className="size-12 shrink-0 rounded-md object-cover" />
          <div className="min-w-0 flex-1 text-xs">
            <p className="text-foreground font-medium">{t('active')}</p>
            <p className="text-muted-foreground truncate" title={fabric.name}>
              {fabric.name}
            </p>
          </div>
          <Button type="button" variant="ghost" size="icon" onClick={clearFabric} aria-label={t('remove')}>
            <X aria-hidden="true" className="size-4" />
          </Button>
        </div>
      )}
      {error === null ? null : (
        <p id={errorId} role="alert" className="text-destructive text-xs">
          {t(`error.${error}`, { maxMb: CUSTOM_FABRIC_MAX_BYTES / (1024 * 1024) })}
        </p>
      )}
      <p id={helpId} className="text-muted-foreground text-xs">
        {t('help')}
      </p>
    </div>
  );
}
