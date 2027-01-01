import type {
  CreateOrderPayload,
  Order,
  OrderPaymentMethod,
  OrderPaymentStatus,
  OrderStatus,
} from '@/app/[locale]/(shop)/(protected)/orders/_lib/schemas/order.schema';
import { CreateOrderPayloadSchema, OrderListSchema, OrderSchema } from '@/app/[locale]/(shop)/(protected)/orders/_lib/schemas/order.schema';
import { ENDPOINTS } from '@/shared/api/endpoints';
import { API_BASE_URL, apiClient } from '@/shared/api/legacy/http';

// Order schemas own the domain type; these aliases preserve storefront endpoint names.
// Responses are validated through OrderSchema by the API client.
export type StorefrontOrder = Order;
export type StorefrontOrderStatus = OrderStatus;
export type StorefrontPaymentMethod = OrderPaymentMethod;
export type StorefrontPaymentStatus = OrderPaymentStatus;
export type StorefrontOrderItem = Order['items'][number];
export type { CreateOrderPayload };

export async function getOrders(): Promise<StorefrontOrder[]> {
  return apiClient.get<StorefrontOrder[]>(`${API_BASE_URL}${ENDPOINTS.orders.list}`, undefined, { schema: OrderListSchema });
}

export async function getOrder(id: string): Promise<StorefrontOrder> {
  return apiClient.get<StorefrontOrder>(`${API_BASE_URL}${ENDPOINTS.orders.detail(id)}`, undefined, { schema: OrderSchema });
}

export async function cancelOrder(id: string): Promise<StorefrontOrder> {
  return apiClient.post<StorefrontOrder>(`${API_BASE_URL}${ENDPOINTS.orders.cancel(id)}`, undefined, { schema: OrderSchema });
}

export async function createOrder(data: CreateOrderPayload): Promise<StorefrontOrder> {
  const parsed = CreateOrderPayloadSchema.parse(data);
  return apiClient.post<StorefrontOrder>(`${API_BASE_URL}${ENDPOINTS.orders.list}`, parsed, { schema: OrderSchema });
}
