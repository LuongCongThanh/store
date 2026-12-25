'use client';

import { useCallback, useRef, useState } from 'react';
import dynamic from 'next/dynamic';
import Image from 'next/image';

import type { PanInfo } from 'framer-motion';
import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { Box, ChevronLeft, ChevronRight, Images, Maximize2, X } from 'lucide-react';
import { useTranslations } from 'next-intl';

import { useSupportsWebGL2 } from '@/app/[locale]/(shop)/products/_lib/hooks/useSupportsWebGL2';
import type { GalleryImage } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';
import type { VestDesign } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { Dialog, DialogClose, DialogContent, DialogTitle } from '@/shared/components/Dialog';
import { cn } from '@/shared/styles/cn';
import { projectMomentum, SPRING_MOMENTUM, SPRING_UI } from '@/shared/styles/motion';

// docs/canonical/business/product-3d-viewer.md#thời-điểm-tải — 3D là khung mặc định khi có WebGL2, nhưng
// three.js chỉ tải ở client sau hydrate, không bao giờ trong SSR hay ở layout phía trên PDP. Trong lúc chờ,
// gallery vẫn hiện ảnh đầu (LCP) bên dưới khung 3D.
const ProductViewer3D = dynamic(async () => import('@/app/[locale]/(shop)/products/_lib/components/detail/ProductViewer3D'), {
  ssr: false,
  loading: () => null,
});

type GalleryView = 'model' | 'photos';

interface ProductGalleryProps {
  readonly images: readonly GalleryImage[];
  readonly name: string;
  /** Hex of the selected Color for the 3D material; `null` before one is picked. */
  readonly color3D: string | null;
  /** Lapel, lining, buttons, pattern and monogram shown on the 3D jacket. */
  readonly design: VestDesign;
  /** Object URL of the shopper's own fabric photo, shown on the 3D jacket; `null` for the generated cloth. */
  readonly fabricImageUrl: string | null;
  /** The Product is one the 3D jacket illustrates (a vest); anything else shows only its photos. */
  readonly isVest: boolean;
}

/** How far the projected resting point of a flick must land before it commits to the next image. */
const COMMIT_DISTANCE_PX = 90;

const slideVariants = {
  enter: (direction: number) => ({ x: direction > 0 ? '42%' : '-42%', opacity: 0, scale: 0.98 }),
  center: { x: '0%', opacity: 1, scale: 1 },
  exit: (direction: number) => ({ x: direction > 0 ? '-42%' : '42%', opacity: 0, scale: 0.98 }),
};

const fadeVariants = {
  enter: { opacity: 0 },
  center: { opacity: 1 },
  exit: { opacity: 0 },
};

const OVERLAY_BUTTON =
  'bg-background/85 text-foreground hover:bg-background focus-visible:ring-ring flex size-11 items-center justify-center rounded-full shadow-sm backdrop-blur-md transition-colors focus-visible:ring-2 focus-visible:outline-none';

/** Hiện nút trước/sau trên tablet+; desktop chỉ hiện khi hover/focus để ảnh không bị che. */
const SIDE_ARROW = 'absolute top-1/2 -translate-y-1/2 max-sm:hidden lg:opacity-0 lg:group-focus-within:opacity-100 lg:group-hover:opacity-100';

/** Left/right arrow → one image back/forward; any other key → no move. */
function arrowKeyStep(key: string): -1 | 0 | 1 {
  if (key === 'ArrowRight') return 1;
  if (key === 'ArrowLeft') return -1;
  return 0;
}

interface SwipeablePhotoProps {
  readonly image: GalleryImage;
  readonly alt: string;
  readonly direction: number;
  /** More than one photo and the photo (not 3D) is showing. */
  readonly canSwipe: boolean;
  readonly isFirst: boolean;
  readonly onCommit: (step: number) => void;
}

/**
 * One photo that follows the finger and commits when the projected flick lands past the threshold.
 * Reduced motion: no drag, a short crossfade; the arrows, thumbnails and keys still change photo.
 */
function SwipeablePhoto({ image, alt, direction, canSwipe, isFirst, onCommit }: SwipeablePhotoProps): React.JSX.Element {
  const prefersReducedMotion = useReducedMotion() ?? false;
  const isDraggable = canSwipe && !prefersReducedMotion;

  const handleDragEnd = (_event: unknown, info: PanInfo): void => {
    const projected = info.offset.x + projectMomentum(info.velocity.x);
    if (projected <= -COMMIT_DISTANCE_PX) onCommit(1);
    else if (projected >= COMMIT_DISTANCE_PX) onCommit(-1);
  };

  return (
    <AnimatePresence initial={false} custom={direction}>
      <motion.div
        key={image.url}
        custom={direction}
        variants={prefersReducedMotion ? fadeVariants : slideVariants}
        initial="enter"
        animate="center"
        exit="exit"
        transition={prefersReducedMotion ? { duration: 0.2, ease: 'easeOut' } : SPRING_MOMENTUM}
        drag={isDraggable ? 'x' : false}
        dragConstraints={{ left: 0, right: 0 }}
        dragElastic={0.5}
        dragMomentum={false}
        onDragEnd={isDraggable ? handleDragEnd : undefined}
        className={cn('absolute inset-0 select-none', isDraggable && 'cursor-grab active:cursor-grabbing')}
      >
        <Image
          src={image.url}
          alt={alt}
          fill
          priority={isFirst}
          draggable={false}
          sizes="(max-width: 1024px) 100vw, 58vw"
          className="pointer-events-none object-cover"
        />
      </motion.div>
    </AnimatePresence>
  );
}

interface StepButtonsProps {
  readonly onStep: (step: number) => void;
  readonly className?: string;
}

function StepButtons({ onStep, className }: StepButtonsProps): React.JSX.Element {
  const t = useTranslations('product.detail.gallery');
  return (
    <>
      <button
        type="button"
        onClick={() => {
          onStep(-1);
        }}
        aria-label={t('previous')}
        className={cn(OVERLAY_BUTTON, className, 'left-3')}
      >
        <ChevronLeft aria-hidden="true" className="size-5" />
      </button>
      <button
        type="button"
        onClick={() => {
          onStep(1);
        }}
        aria-label={t('next')}
        className={cn(OVERLAY_BUTTON, className, 'right-3')}
      >
        <ChevronRight aria-hidden="true" className="size-5" />
      </button>
    </>
  );
}

interface GalleryThumbnailsProps {
  readonly images: readonly GalleryImage[];
  /** `null` while the 3D view replaces the photo. */
  readonly activeIndex: number | null;
  readonly onSelect: (index: number) => void;
  /** Present when the device can draw the 3D view: a "3D" entry leads the strip. */
  readonly model: { readonly isActive: boolean; readonly onSelect: () => void } | null;
}

const THUMB =
  'bg-muted focus-visible:ring-ring relative aspect-[4/5] w-20 shrink-0 overflow-hidden rounded-lg transition-opacity duration-200 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none';

function ActiveThumbRing(): React.JSX.Element {
  const prefersReducedMotion = useReducedMotion() ?? false;
  return (
    <motion.span
      layoutId="gallery-active-thumb"
      transition={prefersReducedMotion ? { duration: 0 } : SPRING_UI}
      className="border-foreground pointer-events-none absolute inset-0 rounded-lg border-2"
    />
  );
}

/** A row on tablets, a column beside the image on desktop; phones use the swipe and the progress dots. */
function GalleryThumbnails({ images, activeIndex, onSelect, model }: GalleryThumbnailsProps): React.JSX.Element {
  const t = useTranslations('product.detail.gallery');

  return (
    <div className="flex gap-3 overflow-x-auto pb-1 max-sm:hidden lg:max-h-[min(80vh,46rem)] lg:w-20 lg:shrink-0 lg:flex-col lg:overflow-x-visible lg:overflow-y-auto lg:pb-0">
      {model === null ? null : (
        <button
          type="button"
          onClick={model.onSelect}
          aria-label={t('view3d')}
          aria-current={model.isActive}
          className={cn(
            THUMB,
            'text-foreground flex flex-col items-center justify-center gap-1',
            model.isActive ? 'opacity-100' : 'opacity-60 hover:opacity-100',
          )}
        >
          <Box aria-hidden="true" className="size-6" />
          <span className="text-xs font-semibold">3D</span>
          {model.isActive ? <ActiveThumbRing /> : null}
        </button>
      )}
      {images.map((image, index) => {
        const isActive = activeIndex === index;
        return (
          <button
            key={image.url}
            type="button"
            onClick={() => {
              onSelect(index);
            }}
            aria-label={t('goTo', { index: index + 1 })}
            aria-current={isActive}
            className={cn(THUMB, isActive ? 'opacity-100' : 'opacity-60 hover:opacity-100')}
          >
            <Image src={image.url} alt="" fill sizes="80px" className="object-cover" />
            {isActive ? <ActiveThumbRing /> : null}
          </button>
        );
      })}
    </div>
  );
}

interface GalleryZoomDialogProps {
  readonly open: boolean;
  readonly onOpenChange: (open: boolean) => void;
  readonly image: GalleryImage;
  readonly alt: string;
  readonly name: string;
  readonly position: { readonly index: number; readonly total: number };
  readonly onStep: (step: number) => void;
  /** Dialog không có `DialogTrigger`, nên phải chỉ rõ nơi trả focus khi đóng. */
  readonly returnFocusRef: React.RefObject<HTMLButtonElement | null>;
}

/** Full-screen photo on a dark surface, same index as the gallery; Radix owns focus trap and Escape. */
function GalleryZoomDialog({ open, onOpenChange, image, alt, name, position, onStep, returnFocusRef }: GalleryZoomDialogProps): React.JSX.Element {
  const t = useTranslations('product.detail.gallery');
  const hasMany = position.total > 1;

  const handleKeyDown = (event: React.KeyboardEvent<HTMLDivElement>): void => {
    const step = arrowKeyStep(event.key);
    if (hasMany && step !== 0) onStep(step);
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        showCloseButton={false}
        aria-describedby={undefined}
        onKeyDown={handleKeyDown}
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          returnFocusRef.current?.focus();
        }}
        className="h-[min(92dvh,64rem)] max-w-[calc(100%-1rem)] gap-0 overflow-hidden border-0 bg-black p-0 sm:max-w-[min(92vw,56rem)]"
      >
        <DialogTitle className="sr-only">{t('zoomTitle', { name })}</DialogTitle>
        <div className="relative size-full">
          <Image src={image.url} alt={alt} fill sizes="92vw" className="object-contain" />
        </div>
        <DialogClose aria-label={t('close')} className={cn(OVERLAY_BUTTON, 'absolute top-3 right-3')}>
          <X aria-hidden="true" className="size-5" />
        </DialogClose>
        {hasMany ? (
          <>
            <StepButtons onStep={onStep} className="absolute top-1/2 -translate-y-1/2" />
            <span className="bg-background/85 text-foreground absolute bottom-3 left-1/2 -translate-x-1/2 rounded-full px-3 py-1 text-xs font-medium tabular-nums">
              {t('position', position)}
            </span>
          </>
        ) : null}
      </DialogContent>
    </Dialog>
  );
}

interface GalleryTopControlsProps {
  readonly canShow3D: boolean;
  readonly is3DActive: boolean;
  readonly onToggle3D: () => void;
  readonly onZoom: () => void;
  readonly zoomButtonRef: React.RefObject<HTMLButtonElement | null>;
}

/** 3D toggle on the left (only with WebGL2), enlarge on the right (photos only). */
function GalleryTopControls({ canShow3D, is3DActive, onToggle3D, onZoom, zoomButtonRef }: GalleryTopControlsProps): React.JSX.Element {
  const t = useTranslations('product.detail.gallery');
  return (
    <div className="pointer-events-none absolute inset-x-3 top-3 flex items-start justify-between gap-2 [&>*]:pointer-events-auto">
      {canShow3D ? (
        <button
          type="button"
          onClick={onToggle3D}
          aria-pressed={is3DActive}
          className="bg-background/85 text-foreground hover:bg-background focus-visible:ring-ring flex h-11 items-center gap-2 rounded-full px-4 text-sm font-semibold shadow-sm backdrop-blur-md transition-colors focus-visible:ring-2 focus-visible:outline-none"
        >
          {is3DActive ? <Images aria-hidden="true" className="size-4" /> : <Box aria-hidden="true" className="size-4" />}
          {is3DActive ? t('viewPhotos') : t('view3d')}
        </button>
      ) : (
        <span />
      )}
      {is3DActive ? null : (
        <button ref={zoomButtonRef} type="button" onClick={onZoom} aria-label={t('zoom')} className={OVERLAY_BUTTON}>
          <Maximize2 aria-hidden="true" className="size-4" />
        </button>
      )}
    </div>
  );
}

interface GalleryPositionProps {
  readonly images: readonly GalleryImage[];
  readonly selected: number;
  readonly onStep: (step: number) => void;
}

/** Arrows and a counter from tablet up; phones have no thumbnails, so the position reads as dots. */
function GalleryPosition({ images, selected, onStep }: GalleryPositionProps): React.JSX.Element {
  return (
    <>
      <StepButtons onStep={onStep} className={SIDE_ARROW} />
      <div className="absolute inset-x-0 bottom-4 flex justify-center gap-1.5 sm:hidden" aria-hidden="true">
        {images.map((image, index) => (
          <span
            key={`dot-${image.url}`}
            className={cn(
              'h-1 rounded-full transition-[width,background-color] duration-200',
              index === selected ? 'w-6 bg-white' : 'w-2 bg-white/55',
            )}
          />
        ))}
      </div>
      <span className="bg-background/85 text-foreground absolute right-3 bottom-3 rounded-full px-2.5 py-1 text-xs font-medium tabular-nums backdrop-blur-md max-sm:hidden">
        {selected + 1}/{images.length}
      </span>
    </>
  );
}

export function ProductGallery({ images, name, color3D, design, fabricImageUrl, isVest }: ProductGalleryProps): React.JSX.Element | null {
  const t = useTranslations('product.detail.gallery');
  const supportsWebGL2 = useSupportsWebGL2();
  const canShow3D = isVest && supportsWebGL2;
  const [selected, setSelected] = useState(0);
  // Hướng đi cùng index để frame đang rời vẫn biết phải trượt về phía nào.
  const [direction, setDirection] = useState(0);
  const [isZoomOpen, setIsZoomOpen] = useState(false);
  // Mặc định xem 3D; sản phẩm không phải vest hoặc máy không có WebGL2 luôn thấy ảnh (canShow3D = false, kể cả lúc SSR).
  const [view, setView] = useState<GalleryView>('model');
  const is3DActive = canShow3D && view === 'model';
  const zoomButtonRef = useRef<HTMLButtonElement>(null);

  const total = images.length;

  const paginate = useCallback(
    (step: number) => {
      setDirection(step);
      setSelected((current) => (current + step + total) % total);
    },
    [total],
  );

  const showPhoto = (index: number): void => {
    setView('photos');
    if (index === selected) return;
    setDirection(index > selected ? 1 : -1);
    setSelected(index);
  };

  const handleKeyDown = (event: React.KeyboardEvent<HTMLDivElement>): void => {
    const step = arrowKeyStep(event.key);
    if (total <= 1 || is3DActive || step === 0) return;
    event.preventDefault();
    paginate(step);
  };

  const currentImage = images.at(selected);
  if (currentImage === undefined) return null;

  const currentAlt = currentImage.alt ?? t('imageAlt', { name, index: selected + 1, total });
  const hasMany = total > 1;
  const showPhotoControls = hasMany && !is3DActive;

  return (
    <div className="flex flex-col gap-3 lg:flex-row-reverse lg:gap-4">
      {/* Main frame — full-bleed on phones so the product owns the first screen. */}
      <div
        className="bg-muted group focus-visible:ring-ring relative aspect-[4/5] w-full touch-pan-y overflow-hidden focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none max-sm:-mx-4 max-sm:w-[calc(100%+2rem)] sm:rounded-xl lg:flex-1"
        role="group"
        aria-roledescription="carousel"
        aria-label={t('label', { name })}
        // Khi xem 3D, thanh trượt xoay bên trong nhận focus thay cho khung.
        tabIndex={is3DActive ? -1 : 0}
        onKeyDown={handleKeyDown}
      >
        {/* Ảnh luôn được render: là LCP và là nền chờ khi code 3D đang tải. */}
        <div className={cn('absolute inset-0', is3DActive && 'invisible')} aria-hidden={is3DActive}>
          <SwipeablePhoto
            image={currentImage}
            alt={currentAlt}
            direction={direction}
            canSwipe={showPhotoControls}
            isFirst={selected === 0}
            onCommit={paginate}
          />
        </div>
        {is3DActive ? (
          <section className="absolute inset-0" aria-label={t('viewer3dLabel')}>
            <ProductViewer3D color={color3D} design={design} fabricImageUrl={fabricImageUrl} />
          </section>
        ) : null}

        <GalleryTopControls
          canShow3D={canShow3D}
          is3DActive={is3DActive}
          onToggle3D={() => {
            setView(is3DActive ? 'photos' : 'model');
          }}
          onZoom={() => {
            setIsZoomOpen(true);
          }}
          zoomButtonRef={zoomButtonRef}
        />

        {showPhotoControls ? <GalleryPosition images={images} selected={selected} onStep={paginate} /> : null}
      </div>

      <span role="status" aria-live="polite" className="sr-only">
        {hasMany ? t('position', { index: selected + 1, total }) : ''}
      </span>

      {hasMany || canShow3D ? (
        <GalleryThumbnails
          images={images}
          activeIndex={is3DActive ? null : selected}
          onSelect={showPhoto}
          model={
            canShow3D
              ? {
                  isActive: is3DActive,
                  onSelect: () => {
                    setView('model');
                  },
                }
              : null
          }
        />
      ) : null}

      <GalleryZoomDialog
        open={isZoomOpen}
        onOpenChange={setIsZoomOpen}
        image={currentImage}
        alt={currentAlt}
        name={name}
        position={{ index: selected + 1, total }}
        onStep={paginate}
        returnFocusRef={zoomButtonRef}
      />
    </div>
  );
}
