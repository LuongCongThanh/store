import { expect, test } from '@playwright/test';

test.describe('PDP (variant selection and unavailable purchase)', () => {
  test('a Product with variants keeps purchase unavailable after Color+Size selection', async ({ page }) => {
    await page.goto('/vi/products/running-shoe-alpha');
    await expect(page.getByRole('heading', { name: 'Running Shoe Alpha' })).toBeVisible();

    // The 3D jacket only illustrates a vest (Category `bo-vest`): a shoe shows photos only.
    await expect(page.getByRole('button', { name: 'Xem 3D' })).toHaveCount(0);
    await expect(page.locator('canvas')).toHaveCount(0);

    const purchaseButton = page.getByRole('button', { name: 'Sắp mở bán' });
    const priceHint = page.getByText('Chọn màu và size để xem giá chính xác.', { exact: true });
    await expect(purchaseButton).toBeDisabled();
    await expect(priceHint).toBeVisible();

    // An incomplete selection does not resolve a Variant yet.
    await page.getByRole('button', { name: 'Màu black', exact: true }).click();
    await expect(priceHint).toBeVisible();

    await page.getByRole('button', { name: '39', exact: true }).click();
    await expect(priceHint).toBeHidden();

    await expect(purchaseButton).toBeDisabled();
    await expect(page.getByText('Đặt hàng trực tuyến sẽ sớm được mở.')).toBeVisible();
  });

  test('a Product with no Variant still keeps purchase unavailable', async ({ page }) => {
    await page.goto('/vi/products/backpack-commuter');
    await expect(page.getByRole('heading', { name: 'Backpack Commuter' })).toBeVisible();

    await expect(page.getByRole('button', { name: 'Sắp mở bán' })).toBeDisabled();
  });

  test('a selected Color+Size combination resolves its Variant price without enabling purchase', async ({ page }) => {
    await page.goto('/vi/products/running-shoe-alpha');
    await page.getByRole('button', { name: 'Màu white', exact: true }).click();
    await page.getByRole('button', { name: '42', exact: true }).click();

    await expect(page.getByRole('button', { name: 'Màu white', exact: true })).toHaveAttribute('aria-pressed', 'true');
    await expect(page.getByRole('button', { name: '42', exact: true })).toHaveAttribute('aria-pressed', 'true');
    // Fixture price for RUN-WHITE-42 (e2e/support/catalog-fixtures.ts): 1,200,000 + 3 x 10,000.
    await expect(page.getByText(/^1\.230\.000\s₫$/).filter({ visible: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Sắp mở bán' })).toBeDisabled();
  });

  test('[TC-IMG-006] a chosen Color shows its own image first, then the shared image (BR-CAT-05)', async ({ page }) => {
    await page.goto('/vi/products/running-shoe-alpha');
    const thumbnails = page.getByRole('button', { name: /^Xem ảnh \d+$/ });
    // No Color chosen yet: every image of the fixture (e2e/support/catalog-fixtures.ts).
    await expect(thumbnails).toHaveCount(3);

    await page.getByRole('button', { name: 'black', exact: true }).click();

    await expect(thumbnails).toHaveCount(2);
    await expect(thumbnails.nth(0).getByRole('img')).toHaveAttribute('src', /alpha-black\.jpg/);
    await expect(thumbnails.nth(1).getByRole('img')).toHaveAttribute('src', /alpha-sole\.jpg/);
  });

  test('an unknown product slug shows a not-found state instead of crashing', async ({ page }) => {
    await page.goto('/vi/products/does-not-exist');
    await expect(page.getByRole('heading', { name: 'Không tìm thấy sản phẩm' })).toBeVisible();
  });
});
