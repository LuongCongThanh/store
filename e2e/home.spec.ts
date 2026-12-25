import { expect, test } from '@playwright/test';
import type { Locator, Page } from '@playwright/test';

test.describe('Homepage smoke', () => {
  test('renders the opening, both ways in, and the footer', async ({ page }) => {
    await page.goto('/vi/home');

    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Khám phá may đo' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Mua hàng có sẵn' })).toBeVisible();
    await expect(page.locator('footer')).toBeVisible();
  });

  test('"Khám phá may đo" scrolls to the tailoring process with the keyboard', async ({ page }) => {
    await page.goto('/vi/home');

    await page.getByRole('link', { name: 'Khám phá may đo' }).focus();
    await page.keyboard.press('Enter');

    await expect(page).toHaveURL(/#tailoring-process$/);
    await expect(page.getByRole('heading', { level: 2, name: 'Từ buổi tư vấn tới ngày nhận Bộ vest.' })).toBeInViewport();
  });

  test('"Mua hàng có sẵn" navigates to the product listing', async ({ page }) => {
    await page.goto('/vi/home');

    await page.getByRole('link', { name: 'Mua hàng có sẵn' }).click();
    await expect(page).toHaveURL(/\/products/);
  });

  test('header navigation reaches the product listing', async ({ page }) => {
    await page.goto('/vi/home');

    await page.getByRole('link', { name: 'Tất cả sản phẩm' }).first().click();
    await expect(page).toHaveURL(/\/products/);
  });
});

test.describe('Footer on a phone', () => {
  const MIN_TARGET_PX = 44;
  const RING_PX = 2;
  const MOBILE_WIDTHS = [390, 767] as const;

  const footerLinks = (page: Page) => page.getByRole('contentinfo').getByRole('navigation').getByRole('link');

  async function linkBoxes(page: Page) {
    const links = footerLinks(page);
    await expect(links.first()).toBeVisible();

    return links.evaluateAll((elements) =>
      elements.map((element) => {
        const { left, right, top, bottom, width, height } = element.getBoundingClientRect();
        return { name: element.textContent, left, right, top, bottom, width, height };
      }),
    );
  }

  /** The sides on which the viewport or a clipping ancestor cuts off the `ring` px drawn around the element. */
  function clippedRingSides(link: Locator, ring: number) {
    return link.evaluate((element, ringWidth) => {
      const box = element.getBoundingClientRect();
      const clips = [{ left: 0, top: 0, right: document.documentElement.clientWidth, bottom: window.innerHeight }];
      for (let parent = element.parentElement; parent && parent !== document.body; parent = parent.parentElement) {
        if (getComputedStyle(parent).overflow !== 'visible') clips.push(parent.getBoundingClientRect());
      }

      return clips.flatMap((clip) => [
        ...(box.left - ringWidth < clip.left ? ['left'] : []),
        ...(box.top - ringWidth < clip.top ? ['top'] : []),
        ...(box.right + ringWidth > clip.right ? ['right'] : []),
        ...(box.bottom + ringWidth > clip.bottom ? ['bottom'] : []),
      ]);
    }, ring);
  }

  for (const locale of ['vi', 'en'] as const) {
    test(`TC-FOOTER-001: every footer link is at least 44 by 44 px below 768 px (${locale})`, async ({ page }) => {
      await page.goto(`/${locale}/home`);

      for (const width of MOBILE_WIDTHS) {
        await page.setViewportSize({ width, height: 844 });
        const boxes = await linkBoxes(page);
        const tooSmall = boxes.filter((box) => box.width < MIN_TARGET_PX || box.height < MIN_TARGET_PX);
        expect(tooSmall, `links under 44 px at ${String(width)} px`).toEqual([]);
      }
    });

    test(`TC-FOOTER-002: footer links do not overlap and the page does not scroll sideways below 768 px (${locale})`, async ({ page }) => {
      await page.goto(`/${locale}/home`);

      for (const width of MOBILE_WIDTHS) {
        await page.setViewportSize({ width, height: 844 });
        const boxes = await linkBoxes(page);
        const overlaps = boxes.flatMap((a, index) =>
          boxes
            .slice(index + 1)
            .filter((b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom)
            .map((b) => `${a.name} / ${b.name}`),
        );
        expect(overlaps, `overlapping links at ${String(width)} px`).toEqual([]);

        const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
        expect(sideways, `horizontal overflow at ${String(width)} px`).toBe(0);
      }
    });

    test(`TC-FOOTER-003: Tab shows an uncut focus ring around the whole target of each footer link at 390 px (${locale})`, async ({ page }) => {
      await page.setViewportSize({ width: 390, height: 844 });
      await page.goto(`/${locale}/home`);
      const links = footerLinks(page);
      await links.first().focus();
      await page.keyboard.press('Shift+Tab');

      for (const link of await links.all()) {
        await page.keyboard.press('Tab');
        await expect(link).toBeFocused();
        await expect(link).toHaveCSS('box-shadow', new RegExp(`0px 0px 0px ${String(RING_PX)}px`));
        expect((await link.boundingBox())?.height).toBeGreaterThanOrEqual(MIN_TARGET_PX);
        expect(await clippedRingSides(link, RING_PX)).toEqual([]);
      }
    });
  }
});
