import Link from 'next/link';

import { useLocale, useTranslations } from 'next-intl';

// Section anchors of the atelier home page (docs/canonical/business/atelier-home.md).
const HOME_ANCHORS = { process: 'tailoring-process', contact: 'contact' } as const;

interface FooterLink {
  readonly href: string;
  readonly label: string;
}

interface FooterGroup {
  readonly heading: string;
  readonly links: readonly FooterLink[];
}

export function Footer() {
  const t = useTranslations('common');
  const locale = useLocale();
  const home = `/${locale}/home`;

  // The store has no support phone or email yet: the footer points at the home Contact section instead of placeholder details.
  const groups: readonly FooterGroup[] = [
    {
      heading: t('footer.tailoringHeading'),
      links: [
        { href: `${home}#${HOME_ANCHORS.process}`, label: t('footer.tailoringProcess') },
        { href: `${home}#${HOME_ANCHORS.contact}`, label: t('footer.contact') },
      ],
    },
    {
      heading: t('footer.shopHeading'),
      links: [{ href: `/${locale}/products`, label: t('allProducts') }],
    },
    {
      heading: t('footer.accountHeading'),
      links: [
        { href: `/${locale}/login`, label: t('login') },
        { href: `/${locale}/register`, label: t('footer.register') },
        { href: `/${locale}/orders`, label: t('footer.orders') },
      ],
    },
  ];

  return (
    // Statement close instead of the generic "columns of links + tiny copyright" template
    // (design.md; historical footer adjustment) — the brand statement leads on its own, the utility
    // links sit in one row below a divider instead of competing as equal-weight columns beside it.
    <footer className="bg-surface-inverse text-surface-inverse-foreground">
      <div className="mx-auto max-w-7xl px-4 py-16 sm:px-6 md:py-20 lg:px-8">
        <p className="font-display max-w-3xl min-w-0 text-4xl font-black tracking-tighter [overflow-wrap:anywhere] sm:text-5xl md:text-6xl">
          ANTIGRAVITY<span className="text-white/40">.STORE</span>
        </p>
        <p className="mt-4 max-w-md text-sm text-white/70 md:text-base">{t('footer.statement')}</p>

        <nav aria-label={t('footer.navLabel')} className="mt-12 flex flex-wrap gap-x-16 gap-y-8 border-t border-white/10 pt-8 md:mt-16 md:pt-10">
          {groups.map((group) => (
            <div key={group.heading}>
              <h3 className="text-xs font-semibold tracking-wide text-white/50 uppercase">{group.heading}</h3>
              <ul className="mt-3 space-y-2 text-sm max-md:mt-1 max-md:space-y-0">
                {group.links.map((link) => (
                  <li key={link.href}>
                    <Link
                      href={link.href}
                      className="rounded text-white/80 transition-colors duration-(--duration-fast) outline-none hover:text-white focus-visible:ring-2 focus-visible:ring-white/70 max-md:inline-flex max-md:min-h-11 max-md:min-w-11 max-md:items-center"
                    >
                      {link.label}
                    </Link>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </nav>

        <div className="mt-10 border-t border-white/10 pt-6 text-xs text-white/50">
          <span>{t('footer.copyright', { year: new Date().getFullYear() })}</span>
        </div>
      </div>
    </footer>
  );
}
