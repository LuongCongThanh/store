'use client';

// Hallmark redesign · design-system: DESIGN.md · scope: app page (functional, no enrichment)
import Link from 'next/link';

import { ChevronLeft } from 'lucide-react';
import { useLocale, useTranslations } from 'next-intl';

import { canCancelOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/api/order-transitions';
import { OrderStatusBadge } from '@/app/[locale]/(shop)/(protected)/orders/_lib/components/shared/OrderStatusBadge';
import { useCancelOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useCancelOrder';
import { useOrder } from '@/app/[locale]/(shop)/(protected)/orders/_lib/queries/detail/useOrder';
import { formatOrderDate } from '@/app/[locale]/(shop)/(protected)/orders/_lib/utils/formatOrderDate';
import { ApiError } from '@/shared/api/errors/api-error';
import { Button } from '@/shared/components/Button';
import { QueryState } from '@/shared/components/QueryState';
import { Separator } from '@/shared/components/Separator';
import { formatCurrency } from '@/shared/utils/currency';

interface OrderDetailClientProps {
  readonly id: string;
}

export function OrderDetailClient({ id }: OrderDetailClientProps): React.JSX.Element {
  const locale = useLocale();
  const t = useTranslations('common');
  const tOrder = useTranslations('order');
  const { data: order, isPending, error, refetch } = useOrder(id);
  const cancelOrder = useCancelOrder(id);

  const notFound = error instanceof ApiError && error.isNotFound;

  return (
    <>
      <Link
        href={`/${locale}/orders`}
        className="text-secondary-600 hover:text-secondary-700 mb-4 inline-flex items-center gap-1 text-sm font-medium transition-colors"
      >
        <ChevronLeft className="size-4" />
        {tOrder('myOrders')}
      </Link>
      <QueryState
        isLoading={isPending}
        error={!notFound && (error != null || order == null) ? (error ?? new Error(tOrder('loadError'))) : null}
        onRetry={() => {
          refetch().catch(() => {
            /* error state already surfaced via isError */
          });
        }}
        loadingLabel={t('loading')}
        errorTitle={tOrder('loadError')}
        errorDescription={tOrder('retryHint')}
        errorFallbackDescription={t('errorDescription')}
        retryLabel={t('retry')}
      >
        {notFound || order == null ? (
          <p className="text-center">Không tìm thấy đơn hàng.</p>
        ) : (
          <>
            <div className="mb-6 flex items-center justify-between gap-3 border-b pb-4">
              <div className="min-w-0">
                <h1 className="text-xl font-bold text-balance">Đơn #{order.code}</h1>
                <p className="text-muted-foreground text-sm">{formatOrderDate(order.created_at, locale, { withTime: true })}</p>
              </div>
              <OrderStatusBadge status={order.status} />
            </div>

            <div className="bg-card space-y-3 rounded-xl border p-4">
              {order.items.map((item) => (
                <div key={item.id} className="flex justify-between gap-3 text-sm">
                  <span className="min-w-0">
                    {item.product_name} x{item.quantity}
                  </span>
                  <span className="shrink-0 font-medium">{formatCurrency(item.subtotal)}</span>
                </div>
              ))}
              <Separator />
              <div className="flex justify-between font-semibold">
                <span>Tổng cộng</span>
                <span className="text-primary">{formatCurrency(order.total)}</span>
              </div>
            </div>

            <div className="bg-card mt-4 space-y-1 rounded-xl border p-4 text-sm">
              <p>
                <span className="font-medium">Địa chỉ:</span> {order.address}
              </p>
              <p>
                <span className="font-medium">Thanh toán:</span> {order.payment_method.toUpperCase()}
              </p>
              {order.note.length > 0 ? (
                <p>
                  <span className="font-medium">Ghi chú:</span> {order.note}
                </p>
              ) : null}
            </div>

            {canCancelOrder(order) && (
              <Button
                variant="destructive"
                className="mt-4"
                onClick={() => {
                  cancelOrder.mutate();
                }}
                disabled={cancelOrder.isPending}
              >
                {cancelOrder.isPending ? 'Đang huỷ...' : 'Huỷ đơn hàng'}
              </Button>
            )}
            <span role="status" aria-live="polite" className="sr-only">
              {cancelOrder.isPending ? 'Đang huỷ đơn hàng...' : ''}
            </span>

            {/* Returns are not self-service: the store records the request and checks the deadline (GLOSSARY.md — Đổi trả). */}
            {order.status === 'DELIVERED' && (
              <section aria-labelledby="return-guidance-title" className="bg-card mt-4 space-y-1 rounded-xl border p-4 text-sm">
                <h2 id="return-guidance-title" className="font-medium">
                  {tOrder('returnGuidance.title')}
                </h2>
                <p>{tOrder('returnGuidance.policy')}</p>
              </section>
            )}
          </>
        )}
      </QueryState>
    </>
  );
}
