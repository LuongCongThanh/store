'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

import { motion, useMotionValue, useReducedMotion, useSpring, useTransform } from 'framer-motion';
import { Heart, LogOut, Search, ShoppingCart, User, X } from 'lucide-react';
import { useLocale, useTranslations } from 'next-intl';

import { useAuth } from '@/app/[locale]/(auth)/_lib/guard/useAuth';
import { CartDrawer } from '@/app/[locale]/(shop)/cart/_lib/components/CartDrawer';
import { useCart } from '@/app/[locale]/(shop)/cart/_lib/hooks/useCart';
import { useWishlist } from '@/app/[locale]/(shop)/wishlist/_lib/hooks/useWishlist';
import { Button } from '@/shared/components/Button';
import { DesktopMegaMenu } from '@/shared/components/DesktopMegaMenu';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '@/shared/components/DropdownMenu';
import { Input } from '@/shared/components/Input';
import { MobileNav } from '@/shared/components/MobileNav';
import { useHeaderSearch } from '@/shared/hooks/useHeaderSearch';
import { useMergeGuestDataOnLogin } from '@/shared/hooks/useMergeGuestDataOnLogin';
import { cn } from '@/shared/styles/cn';

// Shared hover treatment for every icon-action button (search/account/wishlist/cart) — a small
// lift + shadow-depth increase on hover reads as tactile/dimensional. Appended to the existing
// transition-property list (color/background/border/box-shadow, from Button's own base classes)
// rather than replacing it, so the built-in hover-color transition keeps working — tailwind-merge
// dedupes same-group utilities and would otherwise drop the base one.
// Apple Design pass · springs + instant feedback + materials (safe-mode: no new gesture code)
const ICON_BUTTON_3D =
  'transition-[color,background-color,border-color,box-shadow,transform] hover:-translate-y-0.5 hover:shadow-md active:scale-[0.97] active:duration-100';

/** Small ink pointer-tilt badge next to the wordmark — the header's one deliberate 3D moment. Ink, not
 * brand red: DESIGN.md keeps brand red for price, sale and promotion. Tilts
 * toward the cursor via framer-motion springs on rotateX/rotateY; stays flat when the user prefers
 * reduced motion. */
function LogoMark() {
  const prefersReducedMotion = useReducedMotion();
  const pointerX = useMotionValue(0);
  const pointerY = useMotionValue(0);
  const springConfig = { stiffness: 300, damping: 20, mass: 0.5 };
  const rotateX = useSpring(useTransform(pointerY, [-0.5, 0.5], [14, -14]), springConfig);
  const rotateY = useSpring(useTransform(pointerX, [-0.5, 0.5], [-14, 14]), springConfig);

  const handlePointerMove = (event: React.PointerEvent<HTMLDivElement>) => {
    if (prefersReducedMotion === true) return;
    const rect = event.currentTarget.getBoundingClientRect();
    pointerX.set((event.clientX - rect.left) / rect.width - 0.5);
    pointerY.set((event.clientY - rect.top) / rect.height - 0.5);
  };

  const handlePointerLeave = () => {
    pointerX.set(0);
    pointerY.set(0);
  };

  return (
    <motion.div onPointerMove={handlePointerMove} onPointerLeave={handlePointerLeave} style={{ perspective: 500 }} className="shrink-0">
      <motion.div
        style={{ rotateX, rotateY, transformStyle: 'preserve-3d' }}
        className="bg-foreground text-background flex size-9 items-center justify-center rounded-md text-sm font-black shadow-sm"
        aria-hidden="true"
      >
        A
      </motion.div>
    </motion.div>
  );
}

interface CountBadgeProps {
  readonly count: number;
}

/** Item count on the wishlist and cart buttons. On small phones the circle widens to hold the whole "99+". */
function CountBadge({ count }: CountBadgeProps) {
  if (count === 0) return null;

  const isCapped = count > 99;

  return (
    <span
      className={cn(
        'bg-primary text-primary-foreground absolute -top-0.5 -right-0.5 flex size-4 items-center justify-center rounded-full text-xs font-bold',
        isCapped && 'max-[390px]:w-auto max-[390px]:px-1',
      )}
    >
      {isCapped ? '99+' : count}
    </span>
  );
}

export function Header() {
  const t = useTranslations('common');
  const locale = useLocale();

  const [isScrolled, setIsScrolled] = useState(false);
  const { itemCount } = useCart();
  const { itemCount: wishlistCount } = useWishlist();
  const { isLoggedIn, logout } = useAuth();
  const search = useHeaderSearch(locale);

  useMergeGuestDataOnLogin();

  // Tracks scroll position so the full-width sticky bar can dock flat + elevated (blur, shadow,
  // visible border) once the page scrolls past the top, instead of a static bar — reinforces
  // "always visible on top" with a felt depth change rather than a plain fixed strip.
  useEffect(() => {
    const onScroll = () => {
      setIsScrolled(window.scrollY > 8);
    };
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      window.removeEventListener('scroll', onScroll);
    };
  }, []);

  return (
    // Full-width, edge-to-edge sticky bar (reversal of the earlier floating-inset-bar treatment —
    // requested explicitly). DesktopMegaMenu/MobileNav/CartDrawer don't depend on the header's
    // layout (mega menu positions off its own trigger; mobile nav/cart are portal-based sheets),
    // confirmed when that inset treatment was introduced, so going back to edge-to-edge is safe.
    <header
      className={cn(
        'sticky top-0 z-(--z-index-sticky) w-full border-b transition-[background-color,box-shadow,border-color] duration-(--duration-normal) ease-out',
        isScrolled ? 'bg-background/90 border-border shadow-lg backdrop-blur-md' : 'border-transparent bg-transparent shadow-none',
      )}
    >
      <div className="mx-auto flex h-(--header-height) max-w-7xl items-center justify-between px-4 sm:px-6 lg:px-8">
        {/* Logo */}
        <div className={cn('flex items-center gap-4 lg:gap-8', search.isOpen && 'max-lg:shrink-0')}>
          <Link href={`/${locale}/home`} className="group flex min-h-11 min-w-11 shrink-0 items-center gap-2.5">
            <LogoMark />
            {/* Hidden visually where the row has no room for it: small phones, and the open search box below lg. It stays the link's name. */}
            <span className={cn('font-display text-xl font-black tracking-tighter max-[390px]:sr-only', search.isOpen && 'max-lg:sr-only')}>
              ANTIGRAVITY<span className="text-muted-foreground hidden sm:inline">.STORE</span>
            </span>
          </Link>

          {/* Desktop Nav */}
          <nav className="hidden items-center gap-1 md:flex">
            {[
              { href: `/${locale}/home#tailoring-process`, label: t('tailoring') },
              { href: `/${locale}/products`, label: t('allProducts') },
            ].map((link) => (
              <Link
                key={link.href}
                href={link.href}
                className="text-muted-foreground hover:text-foreground relative rounded-lg p-2 text-sm font-medium transition-colors lg:px-3"
              >
                {link.label}
              </Link>
            ))}

            <DesktopMegaMenu locale={locale} />
            {/* Flash Sale link returns with SalePrice (slice B2). */}
          </nav>
        </div>

        {/* Actions */}
        <div className={cn('flex items-center gap-1', search.isOpen && 'max-lg:min-w-0')}>
          {search.isOpen ? (
            <form onSubmit={search.submit} className="flex min-w-0 items-center gap-2">
              <Input
                autoFocus
                type="text"
                aria-label={t('search')}
                value={search.query}
                onChange={(e) => {
                  search.setQuery(e.target.value);
                }}
                placeholder={t('searchPlaceholder')}
                className="h-11 w-48 min-w-0 rounded-lg sm:w-64"
              />
              <Button type="button" variant="ghost" size="icon" aria-label={t('closeSearch')} onClick={search.close} className={ICON_BUTTON_3D}>
                <X className="size-4" />
              </Button>
            </form>
          ) : (
            <Button
              variant="ghost"
              size="icon"
              aria-label={t('search')}
              onClick={search.open}
              className={cn('hidden sm:inline-flex', ICON_BUTTON_3D)}
            >
              <Search className="size-5" />
            </Button>
          )}

          {isLoggedIn ? (
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon" aria-label={t('account')} className={ICON_BUTTON_3D}>
                  <User className="size-5" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem asChild>
                  <Link href={`/${locale}/account/profile`}>
                    <User /> {t('account')}
                  </Link>
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant="destructive" onClick={logout}>
                  <LogOut /> {t('logout')}
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          ) : (
            <Button variant="ghost" size="icon" aria-label={t('login')} asChild className={ICON_BUTTON_3D}>
              <Link href={`/${locale}/login`} aria-label={t('login')}>
                <User className="size-5" />
              </Link>
            </Button>
          )}

          <Button variant="ghost" size="icon" aria-label={t('wishlist')} className={cn('relative', ICON_BUTTON_3D)} asChild>
            <Link href={`/${locale}/wishlist`} aria-label={t('wishlist')}>
              <Heart className="size-5" />
              <CountBadge count={wishlistCount} />
            </Link>
          </Button>

          <CartDrawer>
            <Button variant="ghost" size="icon" aria-label={t('cart')} className={cn('relative', ICON_BUTTON_3D)}>
              <ShoppingCart className="size-5" />
              <CountBadge count={itemCount} />
            </Button>
          </CartDrawer>

          <MobileNav locale={locale} />
        </div>
      </div>
    </header>
  );
}
