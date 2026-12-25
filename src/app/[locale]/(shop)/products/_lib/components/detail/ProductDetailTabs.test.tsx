import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';

import { ProductDetailTabs } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductDetailTabs';
import { renderWithProviders } from '@/testing/render';

const baseProps = {
  description: 'Áo thun cotton thoáng mát.',
  sku: null,
};

describe('ProductDetailTabs', () => {
  it('shows the product description by default', () => {
    renderWithProviders(<ProductDetailTabs {...baseProps} />);
    expect(screen.getByText('Áo thun cotton thoáng mát.')).toBeInTheDocument();
  });

  it('reveals specs after activating the specs section', async () => {
    const user = userEvent.setup();
    renderWithProviders(<ProductDetailTabs {...baseProps} />);
    await user.click(screen.getByText('Thông số'));
    expect(screen.getByText('Việt Nam')).toBeInTheDocument();
  });

  it('lists the SKU under the description once a Variant is resolved', () => {
    renderWithProviders(<ProductDetailTabs {...baseProps} sku="SM-WHT-L" />);
    expect(screen.getByText('Mã sản phẩm: SM-WHT-L')).toBeInTheDocument();
  });

  it('shows no SKU before a Variant is resolved', () => {
    renderWithProviders(<ProductDetailTabs {...baseProps} />);
    expect(screen.queryByText(/Mã sản phẩm/)).not.toBeInTheDocument();
  });
});
