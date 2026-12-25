import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';

import type { ProductDetail } from '@/app/[locale]/(shop)/products/_lib/api/catalog.api';
import { AddToCartSection } from '@/app/[locale]/(shop)/products/_lib/components/detail/AddToCartSection';
import { useVariantSelection } from '@/app/[locale]/(shop)/products/_lib/hooks/useVariantSelection';
import { renderWithProviders, TestIntlProvider } from '@/testing/render';

const white = { id: 'c-w', code: 'WHT', name: 'Trắng', hex: '#ffffff' };
const black = { id: 'c-b', code: 'BLK', name: 'Đen', hex: '#111111' };
const sizeM = { id: 's-m', code: 'M', name: 'M' };
const sizeL = { id: 's-l', code: 'L', name: 'L' };

const PRODUCT: ProductDetail = {
  id: 'p1',
  slug: 'ao-so-mi',
  name: 'Áo sơ mi',
  description: '',
  categoryId: 'cat',
  gender: 'MEN',
  variants: [
    { id: 'v1', sku: 'SM-WHT-M', price: 100, regularPrice: 100, size: sizeM, color: white },
    { id: 'v2', sku: 'SM-WHT-L', price: 120, regularPrice: 120, size: sizeL, color: white },
    { id: 'v3', sku: 'SM-BLK-M', price: 100, regularPrice: 100, size: sizeM, color: black },
  ],
  images: [],
};

function Harness(): React.JSX.Element {
  const selection = useVariantSelection(PRODUCT);
  return <AddToCartSection productName={PRODUCT.name} {...selection} />;
}

describe('AddToCartSection', () => {
  it('disables a size that has no Variant in the chosen color and says why', async () => {
    const user = userEvent.setup();
    renderWithProviders(<Harness />);

    await user.click(screen.getByRole('button', { name: 'Màu Đen' }));

    expect(screen.getByRole('button', { name: 'Màu Đen' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByRole('button', { name: 'Size L không có màu Đen' })).toBeDisabled();
    expect(screen.getByText('Size gạch ngang không có màu Đen.')).toBeInTheDocument();
  });

  it('asks only for the size when the Product comes in one color', () => {
    const oneColor: ProductDetail = { ...PRODUCT, variants: PRODUCT.variants.filter((variant) => variant.color.code === 'WHT') };
    function OneColorHarness(): React.JSX.Element {
      const selection = useVariantSelection(oneColor);
      return <AddToCartSection productName={oneColor.name} {...selection} />;
    }
    renderWithProviders(<OneColorHarness />);

    expect(screen.getByRole('button', { name: 'Sắp mở bán' })).toHaveAccessibleDescription(
      'Đặt hàng trực tuyến sẽ sớm được mở. Bạn vẫn có thể chọn size để xem giá chính xác.',
    );
  });

  it('keeps ordering disabled and links the reason to the button', () => {
    renderWithProviders(<Harness />);

    const buy = screen.getByRole('button', { name: 'Sắp mở bán' });
    expect(buy).toBeDisabled();
    expect(buy).toHaveAccessibleDescription(/Đặt hàng trực tuyến sẽ sớm được mở/);
  });

  it('renders its labels in English for the en locale', () => {
    render(
      <TestIntlProvider locale="en">
        <Harness />
      </TestIntlProvider>,
    );

    expect(screen.getByRole('button', { name: 'Coming soon' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Share' })).toBeEnabled();
  });
});
