import { expect, test } from '@playwright/test';

test.describe('Catalog browse (PLP + Category + Gender filter)', () => {
  test('gender filter, sort, and pagination reflect on the URL and survive a reload', async ({ page }) => {
    await page.goto('/vi/products');
    await expect(page.getByRole('heading', { name: 'Tất cả sản phẩm' })).toBeVisible();

    // Gender filter — selecting one resets to page 1 and updates the query string.
    await page.getByRole('combobox', { name: 'Giới tính' }).click();
    await page.getByRole('option', { name: 'Nữ' }).click();
    await expect(page).toHaveURL(/[?&]gender=women/);
    await expect(page).toHaveURL(/[?&]page=1/);

    // Sort — changing it also resets to page 1.
    await page.getByRole('combobox', { name: 'Sắp xếp theo' }).click();
    await page.getByRole('option', { name: 'Giá tăng dần' }).click();
    await expect(page).toHaveURL(/[?&]sortBy=price_asc/);
    await expect(page).toHaveURL(/[?&]gender=women/);

    // Reload — the exact filter state (gender + sort) must survive a hard navigation.
    await page.reload();
    await expect(page).toHaveURL(/[?&]gender=women/);
    await expect(page).toHaveURL(/[?&]sortBy=price_asc/);
    await expect(page.getByRole('combobox', { name: 'Giới tính' })).toHaveText('Nữ');
    await expect(page.getByRole('combobox', { name: 'Sắp xếp theo' })).toHaveText('Giá tăng dần');
  });

  test('Category tree renders the pinned catalog fixture and links into a Category page', async ({ page }) => {
    await page.goto('/vi/products');

    const categoryNav = page.getByRole('complementary').getByRole('navigation', { name: 'Danh mục' });
    await expect(categoryNav.getByRole('link', { name: 'Shoes' })).toBeVisible();
    await expect(categoryNav.getByRole('link', { name: 'Tops' })).toBeVisible();
    await expect(categoryNav.getByRole('link', { name: 'Accessories' })).toBeVisible();

    await categoryNav.getByRole('button', { name: 'Shoes' }).press('Space');
    await expect(categoryNav.getByRole('link', { name: 'Running' })).toBeVisible();

    await categoryNav.getByRole('link', { name: 'Running' }).click();
    await expect(page).toHaveURL(/\/categories\/running$/);
    await expect(page.getByRole('heading', { name: 'Running' })).toBeVisible();
  });

  test('pagination on the PLP keeps the page number in the URL and going back restores it', async ({ page }) => {
    // The pinned HTTP fixture has 24 products at pageSize 12, guaranteeing a page 2.
    await page.goto('/vi/products');
    await expect(page.getByRole('heading', { name: 'Tất cả sản phẩm' })).toBeVisible();

    const pageTwoButton = page.getByRole('button', { name: '2', exact: true });
    await expect(pageTwoButton).toBeVisible();
    await pageTwoButton.click();
    await expect(page).toHaveURL(/[?&]page=2/);

    await page.goBack();
    await expect(page).not.toHaveURL(/[?&]page=2/);
  });
});

test.describe('Category names by locale (SF-I18N-01, BR-CAT-10)', () => {
  const cases = [
    { path: '/en/categories/khan-quang', name: 'Scarves', otherLocaleName: 'Khăn quàng' },
    { path: '/en/categories/that-lung', name: 'Thắt lưng', otherLocaleName: undefined },
    { path: '/vi/categories/khan-quang', name: 'Khăn quàng', otherLocaleName: 'Scarves' },
  ] as const;

  for (const { path, name, otherLocaleName } of cases) {
    test(`[TC-CAT-009] ${path}: the server HTML shows no name of the other locale and hydration keeps "${name}"`, async ({ page }) => {
      const hydrationErrors: string[] = [];
      page.on('console', (message) => {
        if (message.type() === 'error' && /hydrat/i.test(message.text())) hydrationErrors.push(message.text());
      });

      const response = await page.goto(path);
      expect(response?.status()).toBe(200);
      // Bỏ <script> (payload dehydrate giữ cả hai tên trong cache); phần còn lại là markup server render.
      const markup = (await response?.text())?.replace(/<script[\s\S]*?<\/script>/g, '') ?? '';
      if (otherLocaleName !== undefined) expect(markup).not.toContain(otherLocaleName);

      await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
      expect(hydrationErrors).toEqual([]);
    });
  }

  test('[TC-CAT-010] after hydration en shows English names, falls back to Vietnamese and keeps slug and filters', async ({ page }) => {
    await page.goto('/en/categories/khan-quang?gender=women');

    await expect(page.getByRole('heading', { level: 1, name: 'Scarves' })).toBeVisible();
    await expect(page.getByRole('navigation', { name: 'Breadcrumb' })).toHaveText(/HomeCategoriesAccessoriesScarves/);
    const categoryNav = page.getByRole('complementary').getByRole('navigation', { name: 'Categories' });
    // Nhánh chứa danh mục đang xem mở sẵn.
    await expect(categoryNav.getByRole('button', { name: 'Accessories' })).toHaveAttribute('aria-expanded', 'true');
    await expect(categoryNav.getByRole('link', { name: 'Scarves' })).toBeVisible();
    await expect(page).toHaveURL(/\/en\/categories\/khan-quang\?gender=women$/);
    await expect(page.getByRole('combobox', { name: 'Gender' })).toHaveText('Women');

    await categoryNav.getByRole('link', { name: 'Thắt lưng' }).click();
    await expect(page).toHaveURL(/\/en\/categories\/that-lung/);
    await expect(page.getByRole('heading', { level: 1, name: 'Thắt lưng' })).toBeVisible();
  });
});
