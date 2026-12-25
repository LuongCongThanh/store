'use client';

import { useId, useRef, useState } from 'react';

import { Eye, RotateCcw, Shirt } from 'lucide-react';
import { useTranslations } from 'next-intl';

import { CustomFabricPicker } from '@/app/[locale]/(shop)/products/_lib/components/detail/CustomFabricPicker';
import { VestShapePicker } from '@/app/[locale]/(shop)/products/_lib/components/detail/VestShapePicker';
import type { CustomFabricControls } from '@/app/[locale]/(shop)/products/_lib/hooks/useCustomFabric';
import type { VestDesignControls } from '@/app/[locale]/(shop)/products/_lib/hooks/useVestDesign';
import type { VestButton, VestLapel, VestPattern } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import {
  illustrativeHex,
  MONOGRAM_MAX_LENGTH,
  sanitizeMonogram,
  VEST_BUTTONS,
  VEST_COLOR_IDS,
  VEST_PATTERNS,
} from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { Button } from '@/shared/components/Button';
import { cn } from '@/shared/styles/cn';

const DESIGNER_TABS = ['shape', 'lapel', 'lining', 'buttons', 'pattern', 'monogram'] as const;
type DesignerTab = (typeof DESIGNER_TABS)[number];

/** Swatch face of each button finish; a CSS stand-in for the material the 3D model uses. */
const BUTTON_SWATCH: Record<VestButton, string> = {
  'horn-dark': 'radial-gradient(circle at 35% 30%, #4a4440, #151413 70%)',
  'horn-brown': 'radial-gradient(circle at 35% 30%, #9a6b47, #5b3a24 70%)',
  gilt: 'radial-gradient(circle at 35% 30%, #f3dc9b, #b8913f 60%, #7d5f22)',
  tonal: '',
};

/** A thumbnail of each cloth pattern drawn over the cloth colour. */
function patternSwatch(pattern: VestPattern): string {
  switch (pattern) {
    case 'plain':
      return 'none';
    case 'pinstripe':
      return 'repeating-linear-gradient(90deg, transparent 0 7px, rgb(255 255 255 / 0.45) 7px 8px)';
    case 'windowpane':
      return 'linear-gradient(90deg, transparent 0 21px, rgb(255 255 255 / 0.4) 21px 23px, transparent 23px), linear-gradient(transparent 0 21px, rgb(255 255 255 / 0.4) 21px 23px, transparent 23px)';
    case 'herringbone':
      return 'repeating-linear-gradient(45deg, rgb(255 255 255 / 0.14) 0 2px, transparent 2px 4px)';
    case 'glen-check':
      return 'repeating-linear-gradient(90deg, rgb(255 255 255 / 0.16) 0 2px, transparent 2px 4px), repeating-linear-gradient(0deg, rgb(255 255 255 / 0.16) 0 2px, transparent 2px 4px), linear-gradient(90deg, transparent 0 15px, rgb(160 190 255 / 0.5) 15px 16px, transparent 16px)';
    case 'tweed':
      return 'radial-gradient(circle at 20% 30%, rgb(255 255 255 / 0.35) 0 1px, transparent 1.5px), radial-gradient(circle at 70% 60%, rgb(230 190 140 / 0.4) 0 1px, transparent 1.5px), radial-gradient(circle at 45% 80%, rgb(255 255 255 / 0.25) 0 1px, transparent 1.5px), repeating-linear-gradient(30deg, rgb(255 255 255 / 0.08) 0 1px, transparent 1px 3px)';
  }
}

const OPTION_LABEL =
  'group flex cursor-pointer flex-col items-center gap-1.5 text-center text-xs has-[:focus-visible]:[&>span:first-of-type]:ring-ring has-[:focus-visible]:[&>span:first-of-type]:ring-2 has-[:focus-visible]:[&>span:first-of-type]:ring-offset-2';
const OPTION_FACE =
  'ring-offset-background relative flex size-11 items-center justify-center overflow-hidden rounded-full border shadow-sm transition-shadow group-has-[:checked]:ring-2 group-has-[:checked]:ring-foreground group-has-[:checked]:ring-offset-2';

interface OptionProps {
  readonly name: string;
  readonly value: string;
  readonly isChecked: boolean;
  readonly label: string;
  readonly face: React.CSSProperties;
  readonly onSelect: () => void;
}

/** One choice of a radio group: a native radio (keyboard and screen readers for free) behind a swatch. */
function Option({ name, value, isChecked, label, face, onSelect }: OptionProps): React.JSX.Element {
  return (
    <label className={OPTION_LABEL}>
      <input type="radio" name={name} value={value} checked={isChecked} onChange={onSelect} className="peer sr-only" />
      <span aria-hidden="true" className={OPTION_FACE} style={face} />
      <span className={cn('text-muted-foreground max-w-16 leading-tight', isChecked && 'text-foreground font-medium')}>{label}</span>
    </label>
  );
}

function OptionRow({ legend, children }: { readonly legend: string; readonly children: React.ReactNode }): React.JSX.Element {
  return (
    <fieldset>
      <legend className="sr-only">{legend}</legend>
      <div className="flex flex-wrap gap-x-3 gap-y-4">{children}</div>
    </fieldset>
  );
}

interface VestDesignerProps extends VestDesignControls {
  /** Hex of the cloth (the selected Color, or the illustrative default) for the pattern swatches. */
  readonly clothHex: string;
  readonly customFabric: CustomFabricControls;
}

/**
 * The jacket designer beside the PDP 3D model: the jacket's shape (Kiểu vest, Kiểu ve, Phom), lapel
 * colour, lining, buttons, cloth pattern and a monogram on the lining, previewed live on `ProductViewer3D`. The design lives in the URL (`useVestDesign`), so
 * the share button beside the buy action sends it along. A preview only: nothing here is ordered or priced yet, and the note says so.
 */
export function VestDesigner({ design, updateDesign, resetDesign, clothHex, customFabric }: VestDesignerProps): React.JSX.Element {
  const t = useTranslations('product.detail.designer');
  const tColor = useTranslations('home.fabrics.swatches');
  const baseId = useId();
  const tabRefs = useRef(new Map<DesignerTab, HTMLButtonElement>());
  const [activeTab, setActiveTab] = useState<DesignerTab>('shape');
  // Ô nhập giữ chữ đang gõ (kể cả dấu cách cuối); URL chỉ nhận bản đã làm sạch.
  const [monogramDraft, setMonogramDraft] = useState(design.monogram);

  const selectTab = (tab: DesignerTab): void => {
    setActiveTab(tab);
    tabRefs.current.get(tab)?.focus();
  };

  const handleTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>): void => {
    const index = DESIGNER_TABS.indexOf(activeTab);
    const last = DESIGNER_TABS.length - 1;
    const nextIndex = { ArrowRight: index === last ? 0 : index + 1, ArrowLeft: index === 0 ? last : index - 1, Home: 0, End: last }[event.key];
    const next = nextIndex === undefined ? undefined : DESIGNER_TABS[nextIndex];
    if (next === undefined) return;
    event.preventDefault();
    selectTab(next);
  };

  const handleMonogramChange = (event: React.ChangeEvent<HTMLInputElement>): void => {
    const draft = sanitizeMonogram(event.target.value);
    setMonogramDraft(draft);
    const monogram = draft.trim();
    // Gõ chữ thêu đầu tiên thì mở lót trong để thấy ngay chữ trên mô hình.
    updateDesign(monogram !== '' && design.monogram === '' ? { monogram, interior: true } : { monogram });
  };

  const handleReset = (): void => {
    setMonogramDraft('');
    customFabric.clearFabric();
    resetDesign();
  };

  const colorFace = (hex: string): React.CSSProperties => ({ backgroundColor: hex });
  const tabId = (tab: DesignerTab): string => `${baseId}-tab-${tab}`;
  const panelId = (tab: DesignerTab): string => `${baseId}-panel-${tab}`;

  const panels: Record<DesignerTab, React.ReactNode> = {
    shape: <VestShapePicker design={design} updateDesign={updateDesign} />,
    lapel: (
      <OptionRow legend={t('tabs.lapel')}>
        <Option
          name={`${baseId}-lapel`}
          value="match"
          isChecked={design.lapel === 'match'}
          label={t('lapelMatch')}
          face={colorFace(clothHex)}
          onSelect={() => {
            updateDesign({ lapel: 'match' });
          }}
        />
        {VEST_COLOR_IDS.map((id) => (
          <Option
            key={id}
            name={`${baseId}-lapel`}
            value={id}
            isChecked={design.lapel === id}
            label={tColor(id)}
            face={colorFace(illustrativeHex(id))}
            onSelect={() => {
              updateDesign({ lapel: id satisfies VestLapel });
            }}
          />
        ))}
      </OptionRow>
    ),
    lining: (
      <OptionRow legend={t('tabs.lining')}>
        {VEST_COLOR_IDS.map((id) => (
          <Option
            key={id}
            name={`${baseId}-lining`}
            value={id}
            isChecked={design.lining === id}
            label={tColor(id)}
            face={colorFace(illustrativeHex(id))}
            onSelect={() => {
              updateDesign({ lining: id, interior: true });
            }}
          />
        ))}
      </OptionRow>
    ),
    buttons: (
      <OptionRow legend={t('tabs.buttons')}>
        {VEST_BUTTONS.map((button) => (
          <Option
            key={button}
            name={`${baseId}-buttons`}
            value={button}
            isChecked={design.buttons === button}
            label={t(`buttonFinish.${button}`)}
            face={button === 'tonal' ? colorFace(clothHex) : { background: BUTTON_SWATCH[button] }}
            onSelect={() => {
              updateDesign({ buttons: button, interior: false });
            }}
          />
        ))}
      </OptionRow>
    ),
    pattern: (
      <div className="space-y-4">
        <OptionRow legend={t('tabs.pattern')}>
          {VEST_PATTERNS.map((pattern) => (
            <Option
              key={pattern}
              name={`${baseId}-pattern`}
              value={pattern}
              isChecked={design.pattern === pattern}
              label={t(`patterns.${pattern}`)}
              face={{ backgroundColor: clothHex, backgroundImage: patternSwatch(pattern) }}
              onSelect={() => {
                updateDesign({ pattern });
              }}
            />
          ))}
        </OptionRow>
        {customFabric.fabric === null ? null : <p className="text-muted-foreground text-xs">{t('customFabric.overridesPattern')}</p>}
        <CustomFabricPicker {...customFabric} />
      </div>
    ),
    monogram: (
      <div className="max-w-sm space-y-1.5">
        <label htmlFor={`${baseId}-monogram`} className="text-sm font-medium">
          {t('monogramLabel')}
        </label>
        <input
          id={`${baseId}-monogram`}
          type="text"
          value={monogramDraft}
          onChange={handleMonogramChange}
          maxLength={MONOGRAM_MAX_LENGTH}
          autoComplete="off"
          spellCheck={false}
          placeholder={t('monogramPlaceholder')}
          aria-describedby={`${baseId}-monogram-help`}
          className="border-input bg-background focus-visible:ring-ring h-11 w-full rounded-md border px-3 text-base focus-visible:ring-2 focus-visible:outline-none"
        />
        <p id={`${baseId}-monogram-help`} className="text-muted-foreground text-xs">
          {t('monogramHelp', { max: MONOGRAM_MAX_LENGTH, count: monogramDraft.length })}
        </p>
      </div>
    ),
  };

  return (
    <section aria-labelledby={`${baseId}-title`} className="bg-card rounded-xl border p-4 sm:p-5" data-testid="vest-designer">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <h2 id={`${baseId}-title`} className="text-base font-semibold">
            {t('title')}
          </h2>
          <p className="text-muted-foreground mt-0.5 text-xs">{t('note')}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            type="button"
            variant="outline"
            size="md"
            aria-pressed={design.shirt}
            className="aria-pressed:bg-foreground aria-pressed:text-background aria-pressed:hover:bg-foreground/90 min-h-11 gap-2"
            onClick={() => {
              updateDesign({ shirt: !design.shirt, interior: false });
            }}
          >
            <Shirt aria-hidden="true" className="size-4" />
            {t('withShirt')}
          </Button>
          <Button
            type="button"
            variant="outline"
            size="md"
            aria-pressed={design.interior}
            className="aria-pressed:bg-foreground aria-pressed:text-background aria-pressed:hover:bg-foreground/90 min-h-11 gap-2"
            onClick={() => {
              updateDesign({ interior: !design.interior });
            }}
          >
            <Eye aria-hidden="true" className="size-4" />
            {t('showInterior')}
          </Button>
        </div>
      </div>

      <div
        role="tablist"
        aria-label={t('tabsLabel')}
        className="-mx-1 mt-4 flex [scrollbar-width:none] gap-1 overflow-x-auto border-b px-1 max-sm:[mask-image:linear-gradient(to_right,black_80%,transparent)]"
      >
        {DESIGNER_TABS.map((tab) => {
          const isActive = tab === activeTab;
          return (
            <button
              key={tab}
              ref={(node) => {
                if (node === null) tabRefs.current.delete(tab);
                else tabRefs.current.set(tab, node);
              }}
              id={tabId(tab)}
              type="button"
              role="tab"
              aria-selected={isActive}
              aria-controls={panelId(tab)}
              tabIndex={isActive ? 0 : -1}
              onClick={() => {
                setActiveTab(tab);
              }}
              onKeyDown={handleTabKeyDown}
              className={cn(
                'focus-visible:ring-ring -mb-px min-h-11 shrink-0 border-b-2 px-3 text-sm whitespace-nowrap transition-colors focus-visible:ring-2 focus-visible:outline-none focus-visible:ring-inset',
                isActive ? 'border-foreground text-foreground font-semibold' : 'text-muted-foreground hover:text-foreground border-transparent',
              )}
            >
              {t(`tabs.${tab}`)}
            </button>
          );
        })}
      </div>

      <div
        id={panelId(activeTab)}
        role="tabpanel"
        aria-labelledby={tabId(activeTab)}
        tabIndex={0}
        className="focus-visible:ring-ring rounded-md pt-4 focus-visible:ring-2 focus-visible:outline-none"
      >
        {panels[activeTab]}
      </div>

      <div className="mt-5 flex flex-wrap gap-2 border-t pt-4">
        <Button type="button" variant="ghost" size="md" className="min-h-11 gap-2" onClick={handleReset}>
          <RotateCcw aria-hidden="true" className="size-4" />
          {t('reset')}
        </Button>
      </div>
    </section>
  );
}
