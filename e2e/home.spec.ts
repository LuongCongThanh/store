import { expect, test } from '@playwright/test';
import type { Locator, Page } from '@playwright/test';

import { DEMO_CUSTOMER, seedGuestCart, submitLogin } from '@/../e2e/support/session';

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

test.describe('Header fits the screen', () => {
  const WIDTHS = [320, 375, 389, 390, 414, 640, 767, 768, 1024, 1280, 1440] as const;
  const SEARCH_WIDTHS = [640, 767, 768, 1023] as const;
  const MIN_TARGET_PX = 44;
  const LABELS = {
    vi: { login: 'Đăng nhập', account: 'Tài khoản', wishlist: 'Yêu thích', cart: 'Giỏ hàng', search: 'Tìm kiếm', closeSearch: 'Đóng tìm kiếm' },
    en: { login: 'Log in', account: 'Account', wishlist: 'Wishlist', cart: 'Cart', search: 'Search', closeSearch: 'Close search' },
  } as const;

  const header = (page: Page) => page.getByRole('banner');

  const sidewaysScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

  /** The header row is only complete once the category tree has added its menu to the desktop navigation. */
  async function openHome(page: Page, locale: 'vi' | 'en') {
    await page.goto(`/${locale}/home`);
    await expect(header(page).getByRole('button', { name: 'Danh mục' })).toBeVisible();
  }

  /** Header controls that stick out of the screen, and pairs that cover each other (the logo link included). */
  function misplacedControls(page: Page) {
    return header(page)
      .locator('a, button, input')
      .evaluateAll((elements) => {
        /** The control with its children: a squeezed logo link lets its wordmark run over the next control, and a badge sticks out of its button. */
        const paintedBox = (element: Element) => {
          const boxes = [element, ...element.children].map((part) => part.getBoundingClientRect());
          const left = Math.min(...boxes.map((box) => box.left));
          const top = Math.min(...boxes.map((box) => box.top));
          return new DOMRect(left, top, Math.max(...boxes.map((box) => box.right)) - left, Math.max(...boxes.map((box) => box.bottom)) - top);
        };
        const controls = elements
          .map((element) => ({ name: element.getAttribute('aria-label') ?? element.textContent, box: paintedBox(element) }))
          .filter(({ box }) => box.width > 0 && box.height > 0);
        const { clientWidth, clientHeight } = document.documentElement;
        const outside = controls
          .filter(({ box }) => box.left < 0 || box.top < 0 || box.right > clientWidth || box.bottom > clientHeight)
          .map(({ name }) => `${name} outside`);
        const overlapping = controls.flatMap(({ name, box: a }, index) =>
          controls
            .slice(index + 1)
            .filter(({ box: b }) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom)
            .map((other) => `${name} / ${other.name}`),
        );
        return [...outside, ...overlapping];
      });
  }

  async function expectHeaderFits(page: Page, width: number) {
    expect.soft(await sidewaysScroll(page), `horizontal overflow at ${String(width)} px`).toBe(0);
    expect.soft(await misplacedControls(page), `misplaced controls at ${String(width)} px`).toEqual([]);
  }

  async function expectTouchTarget(control: Locator) {
    await expect(control).toBeVisible();
    const box = await control.boundingBox();
    expect(box?.width).toBeGreaterThanOrEqual(MIN_TARGET_PX);
    expect(box?.height).toBeGreaterThanOrEqual(MIN_TARGET_PX);
  }

  for (const locale of ['vi', 'en'] as const) {
    const labels = LABELS[locale];

    test(`TC-HEADER-001: the home page does not scroll sideways and header controls fit for a guest (${locale})`, async ({ page }) => {
      await openHome(page, locale);
      await expect(header(page).getByRole('link', { name: labels.login })).toBeVisible();

      for (const width of WIDTHS) {
        await page.setViewportSize({ width, height: 844 });
        await expectHeaderFits(page, width);
      }
    });

    test(`TC-HEADER-002: the home page does not scroll sideways and header controls fit for a customer (${locale})`, async ({ page }) => {
      await openHome(page, locale);
      await header(page).getByRole('link', { name: labels.login }).click();
      await page.waitForURL(/\/login$/);
      await submitLogin(page, DEMO_CUSTOMER);
      await expect(page).toHaveURL(/\/home$/);
      const account = header(page).getByRole('button', { name: labels.account });
      await expect(account).toBeVisible();
      await expect(header(page).getByRole('button', { name: 'Danh mục' })).toBeVisible();

      for (const width of WIDTHS) {
        await page.setViewportSize({ width, height: 844 });
        await expectHeaderFits(page, width);
        await expectTouchTarget(account);
      }
    });

    test(`TC-HEADER-003: header buttons stay 44 by 44 px and the logo link keeps its name on small phones (${locale})`, async ({ page }) => {
      await openHome(page, locale);
      const controls = [
        header(page).getByRole('link', { name: labels.login }),
        header(page).getByRole('link', { name: labels.wishlist }),
        header(page).getByRole('button', { name: labels.cart }),
        header(page).getByRole('button', { name: 'Menu' }),
        header(page).getByRole('link', { name: /ANTIGRAVITY/ }),
      ];

      for (const width of [320, 375]) {
        await page.setViewportSize({ width, height: 844 });
        for (const control of controls) {
          await expectTouchTarget(control);
        }
      }
    });

    test(`TC-HEADER-005: the open search box is usable and does not make the page scroll sideways (${locale})`, async ({ page }) => {
      const query = 'áo khoác dài';
      await openHome(page, locale);
      const input = header(page).getByRole('textbox', { name: labels.search });

      for (const width of SEARCH_WIDTHS) {
        await page.setViewportSize({ width, height: 844 });
        await header(page).getByRole('button', { name: labels.search, exact: true }).click();
        await input.fill(query);
        await expectHeaderFits(page, width);
        const hiddenText = await input.evaluate((element) => element.scrollWidth - element.clientWidth);
        expect(hiddenText, `query cut off at ${String(width)} px`).toBe(0);

        await header(page).getByRole('button', { name: labels.closeSearch }).click();
        await expect(input).toBeHidden();
      }
    });
  }

  test('TC-HEADER-004: the 99+ cart and wishlist badges show in full at 320 px', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 844 });
    await page.goto('/vi/home');
    await seedGuestCart(page, [{ skuId: 'p-1-0-0', quantity: 100 }]);
    await page.evaluate(() => {
      const items = Array.from({ length: 100 }, (_, index) => ({ productId: `p-${String(index)}` }));
      localStorage.setItem('wishlist-storage-v1', JSON.stringify({ version: 1, items }));
    });
    await page.reload();

    for (const control of [
      header(page).getByRole('link', { name: LABELS.vi.wishlist }),
      header(page).getByRole('button', { name: LABELS.vi.cart }),
    ]) {
      const cutOff = await control.getByText('99+').evaluate((badge) => {
        const text = document.createRange();
        text.selectNodeContents(badge);
        const inner = text.getBoundingClientRect();
        const outer = badge.getBoundingClientRect();
        const { clientWidth } = document.documentElement;
        const isTextCut = inner.left < outer.left || inner.right > outer.right || inner.top < outer.top || inner.bottom > outer.bottom;
        return isTextCut || outer.left < 0 || outer.top < 0 || outer.right > clientWidth;
      });
      expect(cutOff).toBe(false);
    }
    expect(await sidewaysScroll(page)).toBe(0);
  });
});
