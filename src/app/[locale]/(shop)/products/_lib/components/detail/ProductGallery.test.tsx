import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { ProductGallery } from '@/app/[locale]/(shop)/products/_lib/components/detail/ProductGallery';
import { useSupportsWebGL2 } from '@/app/[locale]/(shop)/products/_lib/hooks/useSupportsWebGL2';
import { DEFAULT_VEST_DESIGN } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { renderWithProviders } from '@/testing/render';

vi.mock('@/app/[locale]/(shop)/products/_lib/hooks/useSupportsWebGL2', () => ({ useSupportsWebGL2: vi.fn() }));

// jsdom không có WebGL; viewer thật được thay bằng một khung đánh dấu màu nhận được.
vi.mock('next/dynamic', () => ({
  default: () =>
    function ViewerStub({ color }: { readonly color: string | null }): React.JSX.Element {
      return <div data-testid="product-viewer-3d" data-color={color ?? ''} />;
    },
}));

const IMAGES = [
  { url: '/images/products/a.jpg', alt: 'Mặt trước' },
  { url: '/images/products/b.jpg', alt: null },
];

function renderGallery({ isVest = true }: { readonly isVest?: boolean } = {}): void {
  renderWithProviders(
    <ProductGallery images={IMAGES} name="Áo vest" color3D="#243247" design={DEFAULT_VEST_DESIGN} fabricImageUrl={null} isVest={isVest} />,
  );
}

describe('ProductGallery', () => {
  beforeEach(() => {
    vi.mocked(useSupportsWebGL2).mockReturnValue(true);
  });

  it('opens on the 3D jacket in the selected colour when the device has WebGL2', () => {
    renderGallery();

    expect(screen.getByTestId('product-viewer-3d')).toHaveAttribute('data-color', '#243247');
    expect(screen.getByRole('button', { name: 'Xem ảnh' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByRole('button', { name: 'Xem 3D' })).toHaveAttribute('aria-current', 'true');
  });

  it('switches to the photos and back to 3D', async () => {
    const user = userEvent.setup();
    renderGallery();

    await user.click(screen.getByRole('button', { name: 'Xem ảnh' }));

    expect(screen.queryByTestId('product-viewer-3d')).not.toBeInTheDocument();
    expect(screen.getByRole('img', { name: 'Mặt trước' })).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Xem 3D', pressed: false }));

    expect(screen.getByTestId('product-viewer-3d')).toBeInTheDocument();
  });

  it('leaves 3D for the photo picked from the thumbnails', async () => {
    const user = userEvent.setup();
    renderGallery();

    await user.click(screen.getByRole('button', { name: 'Xem ảnh 2' }));

    expect(screen.queryByTestId('product-viewer-3d')).not.toBeInTheDocument();
    // Ảnh mới đang trượt vào (opacity 0 lúc đầu), nên kiểm có trong DOM thay vì đã hiện hẳn.
    expect(screen.getByRole('img', { name: 'Áo vest, ảnh 2 trên 2' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Xem ảnh 2' })).toHaveAttribute('aria-current', 'true');
  });

  it('shows only the photos, without a 3D control, when the device has no WebGL2', () => {
    vi.mocked(useSupportsWebGL2).mockReturnValue(false);
    renderGallery();

    expect(screen.queryByTestId('product-viewer-3d')).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /Xem 3D|Xem ảnh$/ })).not.toBeInTheDocument();
    expect(screen.getByRole('img', { name: 'Mặt trước' })).toBeVisible();
  });

  it('shows only the photos of a Product that is not a vest, even with WebGL2', () => {
    renderGallery({ isVest: false });

    expect(screen.queryByTestId('product-viewer-3d')).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /Xem 3D|Xem ảnh$/ })).not.toBeInTheDocument();
    expect(screen.getByRole('img', { name: 'Mặt trước' })).toBeVisible();
  });
});
