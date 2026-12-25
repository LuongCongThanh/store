export type ShareOutcome = 'shared' | 'copied' | 'cancelled';

/**
 * Chia sẻ bằng Web Share khi trình duyệt có (điện thoại), ngược lại sao chép link. Người dùng huỷ
 * share sheet (`AbortError`) không phải lỗi nên không báo gì. The link is the current URL, so it also
 * carries the jacket design written there by `useVestDesign`.
 */
export async function shareProductLink(title: string): Promise<ShareOutcome> {
  const url = window.location.href;
  if (typeof navigator.share === 'function') {
    try {
      await navigator.share({ title, url });
      return 'shared';
    } catch (error) {
      if (error instanceof DOMException && error.name === 'AbortError') return 'cancelled';
    }
  }
  await navigator.clipboard.writeText(url);
  return 'copied';
}
