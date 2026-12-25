'use client';

import { useId } from 'react';

import { useTranslations } from 'next-intl';

import type { VestDesignControls } from '@/app/[locale]/(shop)/products/_lib/hooks/useVestDesign';
import type { VestFit, VestLapelStyle, VestStyle } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { hasLapels, OFFERED_VEST_STYLES, VEST_FITS, VEST_LAPEL_STYLES } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { cn } from '@/shared/styles/cn';

/*
 * Line drawings of each choice, front view in a 40 × 48 box. They are pictograms, not the 3D shapes:
 * they only have to make the difference between two choices readable at a glance.
 */

const STROKE = { fill: 'none', stroke: 'currentColor', strokeWidth: 1.4, strokeLinejoin: 'round', strokeLinecap: 'round' } as const;

function Dots({ points }: { readonly points: ReadonlyArray<readonly [number, number]> }): React.JSX.Element {
  return (
    <>
      {points.map(([x, y]) => (
        <circle key={`${String(x)}-${String(y)}`} cx={x} cy={y} r={1.3} fill="currentColor" />
      ))}
    </>
  );
}

function StyleGlyph({ style }: { readonly style: VestStyle }): React.JSX.Element {
  const hem = style === 'long' ? 46 : 38;
  // Vai Ý xuôi mềm; các kiểu khác vai vuông có độn.
  const shoulder = style === 'italian' ? 'M14 6 Q8 8 6 13' : 'M14 6 L6 9 L6 13';
  const shoulderRight = style === 'italian' ? 'M26 6 Q32 8 34 13' : 'M26 6 L34 9 L34 13';
  return (
    <svg viewBox="0 0 40 48" aria-hidden="true" className="size-full">
      <path d={`${shoulder} L7 ${String(hem)} L33 ${String(hem)} L34 13`} {...STROKE} />
      <path d={shoulderRight} {...STROKE} />
      {style === 'mandarin' ? (
        <>
          <path d="M14 6 Q20 3 26 6 L26 9 Q20 6.5 14 9 Z" {...STROKE} />
          <path d={`M20 8 L20 ${String(hem)}`} {...STROKE} />
          <Dots
            points={[
              [21.8, 13],
              [21.8, 18],
              [21.8, 23],
              [21.8, 28],
              [21.8, 33],
            ]}
          />
        </>
      ) : style === 'double-breasted' ? (
        <>
          <path d="M14 6 L20 20 L26 6" {...STROKE} />
          <path d="M14 6 L11 13 L15 15 L20 20" {...STROKE} />
          <path d={`M20 20 L26 23 L26 ${String(hem)}`} {...STROKE} />
          <Dots
            points={[
              [15, 23],
              [25, 23],
              [15.5, 28],
              [24.5, 28],
              [15.5, 33],
              [24.5, 33],
            ]}
          />
        </>
      ) : (
        <>
          <path d="M14 6 L20 25 L26 6" {...STROKE} />
          <path d="M14 6 L11 13 L13 14 L20 25 M26 6 L29 13 L27 14 L20 25" {...STROKE} />
          <path d={`M20 25 L20 33 Q20 ${String(hem - 2)} 14 ${String(hem)} M20 33 Q20 ${String(hem - 2)} 26 ${String(hem)}`} {...STROKE} />
          <Dots
            points={
              style === 'long'
                ? [
                    [20, 28],
                    [20, 33],
                    [20, 38],
                  ]
                : [
                    [20, 28],
                    [20, 33],
                  ]
            }
          />
        </>
      )}
    </svg>
  );
}

/** One lapel and its collar, close up, as it sits on the left of the chest. */
function LapelGlyph({ lapelStyle }: { readonly lapelStyle: VestLapelStyle }): React.JSX.Element {
  const outline: Record<VestLapelStyle, string> = {
    notch: 'M24 44 L8 22 L12 17 L16 18 L14 8 L22 4',
    peak: 'M24 44 L8 22 L5 13 L15 18 L14 8 L22 4',
    shawl: 'M24 44 Q6 26 10 14 Q13 6 22 4',
  };
  return (
    <svg viewBox="0 0 40 48" aria-hidden="true" className="size-full">
      <path d={outline[lapelStyle]} {...STROKE} />
      <path d="M22 4 L30 44" {...STROKE} />
    </svg>
  );
}

function FitGlyph({ fit }: { readonly fit: VestFit }): React.JSX.Element {
  const waist = { slim: 4.5, regular: 3, wide: 1 }[fit];
  const side = { slim: 9, regular: 7, wide: 4.5 }[fit];
  const left = side;
  const right = 40 - side;
  return (
    <svg viewBox="0 0 40 48" aria-hidden="true" className="size-full">
      <path
        d={`M14 6 L${String(left)} 9 L${String(left)} 14 Q${String(left + waist)} 26 ${String(left)} 40 L${String(right)} 40 Q${String(right - waist)} 26 ${String(right)} 14 L${String(right)} 9 L26 6`}
        {...STROKE}
      />
      <path d="M14 6 L20 24 L26 6 M20 24 L20 40" {...STROKE} />
    </svg>
  );
}

interface ChoiceProps {
  readonly name: string;
  readonly value: string;
  readonly isChecked: boolean;
  readonly isDisabled?: boolean;
  readonly label: string;
  readonly glyph: React.ReactNode;
  readonly onSelect: () => void;
}

function Choice({ name, value, isChecked, isDisabled = false, label, glyph, onSelect }: ChoiceProps): React.JSX.Element {
  return (
    <label
      className={cn(
        'group relative flex w-18 shrink-0 cursor-pointer flex-col items-center gap-1 rounded-lg border px-1 pt-2 pb-1.5 text-center text-xs transition-colors',
        'has-[:focus-visible]:ring-ring has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-offset-2',
        isChecked
          ? 'border-foreground bg-foreground/[0.04] text-foreground'
          : 'text-muted-foreground hover:text-foreground hover:border-foreground/40',
        isDisabled && 'pointer-events-none opacity-40',
      )}
    >
      <input type="radio" name={name} value={value} checked={isChecked} disabled={isDisabled} onChange={onSelect} className="sr-only" />
      <span className="h-12 w-10">{glyph}</span>
      <span className={cn('leading-tight', isChecked && 'font-medium')}>{label}</span>
    </label>
  );
}

function ChoiceGroup({
  legend,
  note,
  children,
}: {
  readonly legend: string;
  readonly note?: string;
  readonly children: React.ReactNode;
}): React.JSX.Element {
  return (
    <fieldset className="min-w-0">
      <legend className="text-sm font-medium">{legend}</legend>
      {note === undefined ? null : <p className="text-muted-foreground mt-0.5 text-xs">{note}</p>}
      <div className="-mx-1 mt-2 flex [scrollbar-width:none] gap-2 overflow-x-auto px-1 pb-1">{children}</div>
    </fieldset>
  );
}

/**
 * Kiểu vest, Kiểu ve and Phom (docs/canonical/business/tailoring.md#kiểu-vest), the three choices that
 * change the jacket's shape on the 3D model. A double-breasted jacket goes with a peak lapel, so picking
 * it from the default notch lapel switches the lapel too; the shopper can switch it back.
 *
 * Only the offered Kiểu vest are listed; with one left there is nothing to choose, so the group hides.
 */
interface VestShapePickerProps extends Pick<VestDesignControls, 'design' | 'updateDesign'> {
  /** The Kiểu vest to list; the ones the tailor has confirmed by default. */
  readonly styles?: readonly VestStyle[];
}

export function VestShapePicker({ design, updateDesign, styles = OFFERED_VEST_STYLES }: VestShapePickerProps): React.JSX.Element {
  const t = useTranslations('product.detail.designer.shape');
  const baseId = useId();
  const isLapelled = hasLapels(design.style);

  const handleStyle = (style: VestStyle): void => {
    const takesPeak = style === 'double-breasted' && design.lapelStyle === 'notch';
    updateDesign(takesPeak ? { style, lapelStyle: 'peak', interior: false } : { style, interior: false });
  };

  return (
    <div className="space-y-4">
      {styles.length < 2 ? null : (
        <ChoiceGroup legend={t('style')}>
          {styles.map((style) => (
            <Choice
              key={style}
              name={`${baseId}-style`}
              value={style}
              isChecked={design.style === style}
              label={t(`styles.${style}`)}
              glyph={<StyleGlyph style={style} />}
              onSelect={() => {
                handleStyle(style);
              }}
            />
          ))}
        </ChoiceGroup>
      )}

      <ChoiceGroup legend={t('lapelStyle')} note={isLapelled ? undefined : t('noLapel')}>
        {VEST_LAPEL_STYLES.map((lapelStyle) => (
          <Choice
            key={lapelStyle}
            name={`${baseId}-lapel-style`}
            value={lapelStyle}
            isChecked={isLapelled ? design.lapelStyle === lapelStyle : false}
            isDisabled={!isLapelled}
            label={t(`lapelStyles.${lapelStyle}`)}
            glyph={<LapelGlyph lapelStyle={lapelStyle} />}
            onSelect={() => {
              updateDesign({ lapelStyle, interior: false });
            }}
          />
        ))}
      </ChoiceGroup>

      <ChoiceGroup legend={t('fit')}>
        {VEST_FITS.map((fit) => (
          <Choice
            key={fit}
            name={`${baseId}-fit`}
            value={fit}
            isChecked={design.fit === fit}
            label={t(`fits.${fit}`)}
            glyph={<FitGlyph fit={fit} />}
            onSelect={() => {
              updateDesign({ fit });
            }}
          />
        ))}
      </ChoiceGroup>
    </div>
  );
}
