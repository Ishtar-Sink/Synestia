import AxeBuilder from '@axe-core/playwright';
import { expect } from '@playwright/test';
import type { Page } from '@playwright/test';
import { join } from 'node:path';

export const VIEWPORTS = {
  mobile: { width: 360, height: 740 },
  desktop: { width: 1280, height: 800 },
};

export async function preparePage(
  page: Page,
  { width, theme }: { width: number; theme: 'light' | 'dark' },
) {
  await page.setViewportSize({ width, height: width < 720 ? 740 : 800 });
  await page.addInitScript((value) => {
    localStorage.setItem('synestia-theme', value);
  }, theme);
}

export async function expectNoAxeViolations(page: Page) {
  const { violations } = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'])
    .analyze();
  expect(violations).toEqual([]);
}

export async function savePrint(page: Page, name: string) {
  await page.screenshot({
    path: join(process.env.VOSTOK_EVIDENCE ?? 'test-results/prints', `${name}.png`),
    fullPage: true,
  });
}
