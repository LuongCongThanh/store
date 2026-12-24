import { Footer } from '@/shared/components/Footer';
import { Header } from '@/shared/components/Header';
import { readSiteOrigin } from '@/shared/config/env';

interface ShopLayoutProps {
  readonly children: React.ReactNode;
  readonly params: Promise<{ locale: string }>;
}

export default async function ShopLayout({ children, params }: ShopLayoutProps) {
  const { locale } = await params;
  const siteOrigin = readSiteOrigin();

  const jsonLd = {
    '@context': 'https://schema.org',
    '@type': 'WebSite',
    name: 'ANTIGRAVITY.STORE',
    url: `${siteOrigin}/${locale}`,
    potentialAction: {
      '@type': 'SearchAction',
      target: `${siteOrigin}/${locale}/search?q={search_term_string}`,
      'query-input': 'required name=search_term_string',
    },
  };

  return (
    <div className="relative flex min-h-screen flex-col">
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }} />
      <Header />
      <main className="flex-1">{children}</main>
      <Footer />
    </div>
  );
}
