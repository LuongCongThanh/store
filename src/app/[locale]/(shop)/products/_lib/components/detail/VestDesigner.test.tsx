import { useEffect, useState } from 'react';

import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { VestDesigner } from '@/app/[locale]/(shop)/products/_lib/components/detail/VestDesigner';
import { useCustomFabric } from '@/app/[locale]/(shop)/products/_lib/hooks/useCustomFabric';
import type { VestDesign } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { DEFAULT_VEST_DESIGN } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { renderWithProviders } from '@/testing/render';

// Giữ thiết kế trong state thay cho URL, để test chỉ xét hành vi của bảng thiết kế.
function Harness({ onDesign }: { readonly onDesign: (design: VestDesign) => void }): React.JSX.Element {
  const [design, setDesign] = useState(DEFAULT_VEST_DESIGN);
  const customFabric = useCustomFabric();
  useEffect(() => {
    onDesign(design);
  }, [design, onDesign]);
  return (
    <VestDesigner
      design={design}
      updateDesign={(patch) => {
        setDesign((current) => ({ ...current, ...patch }));
      }}
      resetDesign={() => {
        setDesign(DEFAULT_VEST_DESIGN);
      }}
      customFabric={customFabric}
      clothHex="#1E1E21"
    />
  );
}

describe('VestDesigner', () => {
  it('says the design is a preview that does not change the price', () => {
    const onDesign = vi.fn<(design: VestDesign) => void>();
    renderWithProviders(<Harness onDesign={onDesign} />);

    expect(screen.getByText(/chưa phải tuỳ chọn đặt may và không làm đổi giá/)).toBeInTheDocument();
  });

  it('picks a contrast lapel from the lapel tab', async () => {
    const onDesign = vi.fn<(design: VestDesign) => void>();
    const user = userEvent.setup();
    renderWithProviders(<Harness onDesign={onDesign} />);

    await user.click(screen.getByRole('tab', { name: 'Màu ve' }));
    expect(screen.getByRole('radio', { name: 'Cùng vải thân' })).toBeChecked();
    await user.click(screen.getByRole('radio', { name: 'Xanh navy' }));

    expect(screen.getByRole('radio', { name: 'Xanh navy' })).toBeChecked();
    expect(onDesign).toHaveBeenLastCalledWith(expect.objectContaining({ lapel: 'navy' }));
  });

  it('opens on the jacket shape and lists no Kiểu vest while only the classic one is offered', () => {
    const onDesign = vi.fn<(design: VestDesign) => void>();
    renderWithProviders(<Harness onDesign={onDesign} />);

    expect(screen.getByRole('tab', { name: 'Dáng áo' })).toHaveAttribute('aria-selected', 'true');
    expect(screen.queryByRole('group', { name: 'Kiểu vest' })).not.toBeInTheDocument();
    expect(screen.getByRole('radio', { name: 'Ve chữ K' })).toBeChecked();
    expect(screen.getByRole('radio', { name: 'Vừa' })).toBeChecked();
  });

  it('moves between tabs with the arrow keys', async () => {
    const onDesign = vi.fn<(design: VestDesign) => void>();
    const user = userEvent.setup();
    renderWithProviders(<Harness onDesign={onDesign} />);

    await user.click(screen.getByRole('tab', { name: 'Màu ve' }));
    await user.keyboard('{ArrowRight}');

    expect(screen.getByRole('tab', { name: 'Lót trong' })).toHaveAttribute('aria-selected', 'true');
    expect(screen.getByRole('tab', { name: 'Lót trong' })).toHaveFocus();
    expect(screen.getByRole('tabpanel', { name: 'Lót trong' })).toBeInTheDocument();

    await user.keyboard('{End}');
    expect(screen.getByRole('tab', { name: 'Thêu tên' })).toHaveAttribute('aria-selected', 'true');
  });

  it('opens the lining when the first monogram letter is typed and drops disallowed characters', async () => {
    const onDesign = vi.fn<(design: VestDesign) => void>();
    const user = userEvent.setup();
    renderWithProviders(<Harness onDesign={onDesign} />);

    await user.click(screen.getByRole('tab', { name: 'Thêu tên' }));
    await user.type(screen.getByRole('textbox', { name: 'Chữ thêu trên lót' }), 'An!');

    expect(screen.getByRole('textbox', { name: 'Chữ thêu trên lót' })).toHaveValue('An');
    expect(onDesign).toHaveBeenLastCalledWith(expect.objectContaining({ monogram: 'An', interior: true }));
    expect(screen.getByRole('button', { name: 'Xem lót trong' })).toHaveAttribute('aria-pressed', 'true');
  });

  it('resets every choice, including the monogram field', async () => {
    const onDesign = vi.fn<(design: VestDesign) => void>();
    const user = userEvent.setup();
    renderWithProviders(<Harness onDesign={onDesign} />);

    await user.click(screen.getByRole('tab', { name: 'Hoạ tiết vải' }));
    await user.click(screen.getByRole('radio', { name: 'Sọc chỉ' }));
    await user.click(screen.getByRole('tab', { name: 'Thêu tên' }));
    await user.type(screen.getByRole('textbox', { name: 'Chữ thêu trên lót' }), 'An');
    await user.click(screen.getByRole('button', { name: 'Đặt lại thiết kế' }));

    expect(onDesign).toHaveBeenLastCalledWith(DEFAULT_VEST_DESIGN);
    expect(screen.getByRole('textbox', { name: 'Chữ thêu trên lót' })).toHaveValue('');
  });

  describe('with a fabric photo', () => {
    afterEach(() => {
      vi.restoreAllMocks();
    });

    it('rejects a file that is not a photo and explains why', async () => {
      const user = userEvent.setup({ applyAccept: false });
      const onDesign = vi.fn<(design: VestDesign) => void>();
      renderWithProviders(<Harness onDesign={onDesign} />);

      await user.click(screen.getByRole('tab', { name: 'Hoạ tiết vải' }));
      await user.upload(screen.getByLabelText(/Tải ảnh vải lên/), new File(['x'], 'vai.gif', { type: 'image/gif' }));

      expect(screen.getByRole('alert')).toHaveTextContent('Chỉ nhận ảnh .jpg, .png hoặc .webp.');
    });

    it('shows the chosen photo and lets the shopper remove it', async () => {
      vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:fabric');
      vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => undefined);
      const user = userEvent.setup();
      const onDesign = vi.fn<(design: VestDesign) => void>();
      renderWithProviders(<Harness onDesign={onDesign} />);

      await user.click(screen.getByRole('tab', { name: 'Hoạ tiết vải' }));
      await user.upload(screen.getByLabelText(/Tải ảnh vải lên/), new File(['x'], 'tweed.png', { type: 'image/png' }));

      expect(screen.getByText('Đang dùng ảnh vải của bạn')).toBeInTheDocument();
      await user.click(screen.getByRole('button', { name: 'Bỏ ảnh vải' }));
      expect(screen.getByLabelText(/Tải ảnh vải lên/)).toBeInTheDocument();
    });
  });
});
