import { expect, test } from '@playwright/test';
import { VIEWPORTS } from './support/print';

function collectKatexRequests(page: import('@playwright/test').Page) {
  const urls: string[] = [];
  page.on('request', (request) => {
    const url = request.url();
    if (url.includes('/node_modules/') && url.includes('katex')) urls.push(url);
  });
  return urls;
}

test.describe('math formula', () => {
  test('loads KaTeX only on the screen with a formula', async ({ page }) => {
    const urls = collectKatexRequests(page);
    await page.goto('/__preview/math/without');
    await page.waitForLoadState('networkidle');
    expect(urls).toEqual([]);

    await page.goto('/__preview/math/with');
    await page.locator('.katex').first().waitFor();
    expect(urls.some((url) => url.includes('.js'))).toBe(true);
    expect(urls.some((url) => url.includes('.css'))).toBe(true);
  });

  test('renders MathML for screen readers', async ({ page }) => {
    await page.goto('/__preview/math/with');
    await page.locator('.katex').first().waitFor();
    await expect(page.locator('math')).toHaveCount(3);
    for (const html of await page.locator('.katex-html').all()) {
      await expect(html).toHaveAttribute('aria-hidden', 'true');
    }
  });

  test('scrolls a long formula inside its block at 360 px', async ({ page }) => {
    await page.setViewportSize(VIEWPORTS.mobile);
    await page.goto('/__preview/math/with');
    await page.locator('.katex-display').last().waitFor();
    const pageWidth = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(pageWidth).toBeLessThanOrEqual(360);
    const overflows = await page
      .locator('.katex-display')
      .last()
      .locator('xpath=..')
      .evaluate((el) => el.scrollWidth > el.clientWidth);
    expect(overflows).toBe(true);
  });
});
