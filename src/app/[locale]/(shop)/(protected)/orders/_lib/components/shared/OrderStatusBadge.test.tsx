import { render, screen } from '@testing-library/react';
import { NextIntlClientProvider } from 'next-intl';
import { describe, expect, it } from 'vitest';

import type { StorefrontOrderStatus } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';
import { OrderStatusSchema } from '@/app/[locale]/(shop)/(protected)/orders/_lib/schemas/order.schema';
import en from '@/lang/en/order.json';
import vi from '@/lang/vi/order.json';
import { renderWithProviders } from '@/testing/render';

import { OrderStatusBadge } from '@/app/[locale]/(shop)/(protected)/orders/_lib/components/shared/OrderStatusBadge';

const VI_LABELS: Record<StorefrontOrderStatus, string> = {
  PENDING: 'Chờ xác nhận',
  PROCESSING: 'Đang xử lý',
  PACKED: 'Đã đóng gói',
  SHIPPED: 'Đang giao',
  DELIVERED: 'Đã giao',
  CANCELLED: 'Đã huỷ',
};

const EN_LABELS: Record<StorefrontOrderStatus, string> = {
  PENDING: 'Pending confirmation',
  PROCESSING: 'Processing',
  PACKED: 'Packed',
  SHIPPED: 'Shipped',
  DELIVERED: 'Delivered',
  CANCELLED: 'Cancelled',
};

// VI_LABELS là Record<StorefrontOrderStatus, …> nên tập khóa đúng bằng các trạng thái.
const STATUSES = Object.keys(VI_LABELS) as StorefrontOrderStatus[];

describe('OrderStatusBadge', () => {
  it.each(STATUSES)('shows the Vietnamese label for %s', (status) => {
    renderWithProviders(<OrderStatusBadge status={status} />);

    expect(screen.getByText(VI_LABELS[status])).toBeInTheDocument();
  });

  it.each(STATUSES)('shows the English label for %s when the locale is en', (status) => {
    render(
      <NextIntlClientProvider locale="en" messages={{ order: en }}>
        <OrderStatusBadge status={status} />
      </NextIntlClientProvider>,
    );

    expect(screen.getByText(EN_LABELS[status])).toBeInTheDocument();
  });

  it('TC-RET-005: has a label for every order status and no other in both locales', () => {
    expect([...OrderStatusSchema.options].sort()).toEqual([...STATUSES].sort());
    expect(Object.keys(vi.statusLabels).sort()).toEqual([...STATUSES].sort());
    expect(Object.keys(en.statusLabels).sort()).toEqual(Object.keys(vi.statusLabels).sort());
  });
});
