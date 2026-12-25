import { useState } from 'react';

import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';

import { VestShapePicker } from '@/app/[locale]/(shop)/products/_lib/components/detail/VestShapePicker';
import { DEFAULT_VEST_DESIGN, VEST_STYLES } from '@/app/[locale]/(shop)/products/_lib/utils/vestDesign';
import { renderWithProviders } from '@/testing/render';

// Liệt kê đủ năm kiểu, như khi thợ đã xác nhận hết, để test hành vi giữa các kiểu.
function Harness(): React.JSX.Element {
  const [design, setDesign] = useState(DEFAULT_VEST_DESIGN);
  return (
    <VestShapePicker
      styles={VEST_STYLES}
      design={design}
      updateDesign={(patch) => {
        setDesign((current) => ({ ...current, ...patch }));
      }}
    />
  );
}

describe('VestShapePicker', () => {
  it('starts on the classic style with a notch lapel and a regular fit', () => {
    renderWithProviders(<Harness />);

    expect(screen.getByRole('radio', { name: 'Cổ điển' })).toBeChecked();
    expect(screen.getByRole('radio', { name: 'Ve chữ K' })).toBeChecked();
    expect(screen.getByRole('radio', { name: 'Vừa' })).toBeChecked();
  });

  it('switches a double-breasted jacket to a peak lapel', async () => {
    const user = userEvent.setup();
    renderWithProviders(<Harness />);

    await user.click(screen.getByRole('radio', { name: 'Hai hàng khuy' }));

    expect(screen.getByRole('radio', { name: 'Hai hàng khuy' })).toBeChecked();
    expect(screen.getByRole('radio', { name: 'Ve nhọn' })).toBeChecked();
  });

  it('turns off the lapel style for a mandarin collar and says why', async () => {
    const user = userEvent.setup();
    renderWithProviders(<Harness />);

    await user.click(screen.getByRole('radio', { name: 'Cổ trụ' }));

    expect(screen.getByText('Cổ trụ là cổ đứng, không có ve.')).toBeInTheDocument();
    for (const name of ['Ve chữ K', 'Ve nhọn', 'Ve khăn']) expect(screen.getByRole('radio', { name })).toBeDisabled();
  });
});
