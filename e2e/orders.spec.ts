import { expect, test } from '@playwright/test';

import { addMiddlewareLoginHint, DEMO_CUSTOMER, submitLogin } from '@/../e2e/support/session';

// The demo account's order 1001 is seeded DELIVERED on 2026-07-25 (src/testing/msw/mocks/order-fixtures.ts).
const CASES = [
  { locale: 'vi', title: 'Đổi trả', policy: /hotline hoặc Zalo trong vòng 7 ngày kể từ khi giao hàng/ },
  { locale: 'en', title: 'Returns and exchanges', policy: /hotline or Zalo within 7 days of delivery/ },
] as const;

for (const { locale, title, policy } of CASES) {
  test(`TC-RET-006 (SF-RET-01): a delivered order tells the customer how to return it, with no self-service action (${locale})`, async ({ page }) => {
    const orderPath = `/${locale}/orders/1001`;
    await page.setViewportSize({ width: 390, height: 844 });
    // The mock session lives in memory, so the login form's own client-side redirect must open the order.
    await page.goto(`/vi/login?returnUrl=${encodeURIComponent(orderPath)}`);
    await addMiddlewareLoginHint(page);
    await submitLogin(page, DEMO_CUSTOMER);

    await expect(page).toHaveURL(new RegExp(`${orderPath}$`));
    const guidance = page.getByRole('region', { name: title });
    await expect(guidance).toBeVisible();
    await expect(guidance).toContainText(policy);
    await expect(page.getByRole('main').getByRole('button')).toHaveCount(0);

    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(overflow).toBe(0);
  });
}
