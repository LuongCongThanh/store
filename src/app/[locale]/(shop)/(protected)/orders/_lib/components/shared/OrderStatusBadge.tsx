import { useTranslations } from 'next-intl';
import type { ComponentProps } from 'react';

import type { StorefrontOrderStatus } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/orders';
import { Badge } from '@/shared/components/Badge';

// Mỗi trạng thái trong luồng chính (PENDING→PROCESSING→PACKED→SHIPPED→DELIVERED/CANCELLED) có màu badge
// riêng để phân biệt được ở cái nhìn đầu tiên.
// Nhãn nằm ở `order.statusLabels.<STATUS>` của từng locale.
type BadgeVariant = NonNullable<ComponentProps<typeof Badge>['variant']>;

const STATUS_VARIANT: Record<StorefrontOrderStatus, BadgeVariant> = {
  PENDING: 'secondary',
  PROCESSING: 'info',
  PACKED: 'warning',
  SHIPPED: 'default',
  DELIVERED: 'success',
  CANCELLED: 'destructive',
};

export function OrderStatusBadge({ status }: { readonly status: StorefrontOrderStatus }) {
  const t = useTranslations('order.statusLabels');
  return <Badge variant={STATUS_VARIANT[status]}>{t(status)}</Badge>;
}
