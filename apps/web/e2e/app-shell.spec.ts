import { expect, test } from '@playwright/test';
import { profileOk } from './fixtures/onboarding/identity-fixtures';
import { mockApi } from './support/mock-api';

// A guarda de sessão do shell consulta a conta antes de abrir qualquer tela.
test.beforeEach(async ({ page }) => {
  await mockApi(page, { 'GET /account': { body: profileOk } });
});

test.describe('app shell', () => {
  test('shows the bottom nav below 720 px and the sidebar from 720 px', async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    await page.goto('/');
    const nav = page.getByRole('navigation', { name: 'Principal' });
    await expect(nav.getByRole('link')).toHaveCount(4);
    await expect(page.getByRole('complementary')).toHaveCount(0);

    for (const width of [720, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      const sidebar = page.getByRole('complementary');
      await expect(sidebar).toBeVisible();
      await expect(sidebar.getByRole('link')).toHaveCount(4);
      await expect(page.getByRole('navigation', { name: 'Principal' })).toHaveCount(1);
    }
  });

  test('opens the three account options from the menu', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/');
    await page.getByRole('button', { name: 'Menu da conta' }).click();
    await expect(page.getByRole('menuitem')).toHaveText(['Configurações', 'Alternar tema', 'Sair']);
  });

  test('navigates by keyboard with visible focus', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/');
    const study = page.getByRole('link', { name: 'Estudar' });
    for (let i = 0; i < 10; i += 1) {
      await page.keyboard.press('Tab');
      if (await study.evaluate((el) => el === document.activeElement)) break;
    }
    await expect(study).toBeFocused();
    await expect(study).toHaveCSS('outline-style', /solid|auto/);
    await page.keyboard.press('Enter');
    await expect(page).toHaveURL(/\/study$/);
  });

  test('has no horizontal scroll at 360 px', async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    await page.goto('/');
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(360);
  });
});

test.describe('focus layout', () => {
  test('exits directly without a pending answer', async ({ page }) => {
    await page.goto('/__preview/focus');
    await page.getByRole('button', { name: 'Sair' }).click();
    await expect(page).toHaveURL(/\/$/);
  });

  test('asks for confirmation with a pending answer', async ({ page }) => {
    await page.goto('/__preview/focus?pending=true');
    await page.getByRole('button', { name: 'Sair' }).click();
    const dialog = page.getByRole('alertdialog');
    await expect(dialog).toContainText('Sair sem responder?');
    await dialog.getByRole('button', { name: 'Continuar aqui' }).click();
    await expect(dialog).toHaveCount(0);
    await expect(page).toHaveURL(/__preview\/focus/);
  });

  test('truncates a long title at 360 px', async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    await page.goto('/__preview/focus');
    const title = page.getByRole('heading', { level: 1 });
    const metrics = await title.evaluate((el) => {
      const style = getComputedStyle(el);
      return {
        overflowing: el.scrollWidth > el.clientWidth,
        ellipsis: style.textOverflow,
        singleLine: el.getBoundingClientRect().height < parseFloat(style.fontSize) * 1.6,
      };
    });
    expect(metrics).toEqual({ overflowing: true, ellipsis: 'ellipsis', singleLine: true });
  });
});
