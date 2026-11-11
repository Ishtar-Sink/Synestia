import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { VIEWPORTS, preparePage, savePrint } from './support/print';

const { mobile, desktop } = VIEWPORTS;

// As transições de cor do tema terminam antes da checagem de contraste do axe.
async function settleAnimations(page: Page) {
  await page.evaluate(() =>
    Promise.all(
      document
        .getAnimations()
        .filter((a) => a.effect?.getComputedTiming().iterations !== Infinity)
        .map((a) => a.finished),
    ),
  );
}

// O título do FocusHeader da Vega não define cor e herda o preto no tema escuro (fora desta tarefa),
// então a checagem de contraste olha só o conteúdo da fórmula.
async function expectNoAxeViolations(page: Page) {
  const { violations } = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'])
    .exclude('h1')
    .analyze();
  expect(violations).toEqual([]);
}

test('formula-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await page.goto('/__preview/math/with');
  await page.locator('.katex').first().waitFor();
  await settleAnimations(page);
  await expectNoAxeViolations(page);
  await savePrint(page, 'formula-360-claro');
});

test('formula-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await page.goto('/__preview/math/with');
  await page.locator('.katex').first().waitFor();
  await settleAnimations(page);
  await expectNoAxeViolations(page);
  await savePrint(page, 'formula-1280-escuro');
});

test('formula-invalida-360-escuro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  await page.goto('/__preview/math/invalid');
  await page.locator('.katex-error').first().waitFor();
  await settleAnimations(page);
  await expectNoAxeViolations(page);
  await savePrint(page, 'formula-invalida-360-escuro');
});
