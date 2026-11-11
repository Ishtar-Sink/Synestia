import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { profileOk } from './fixtures/onboarding/identity-fixtures';
import { mockApi } from './support/mock-api';
import { VIEWPORTS, expectNoAxeViolations, preparePage, savePrint } from './support/print';

const { mobile, desktop } = VIEWPORTS;

// A guarda de sessão da casca consulta a conta antes de abrir qualquer tela.
test.beforeEach(async ({ page }) => {
  await mockApi(page, { 'GET /account': { body: profileOk } });
});

async function submit(page: Page, expression: string) {
  await page.getByLabel('Sua conta').fill(expression);
  await page.getByRole('button', { name: 'Montar a conta' }).click();
}

async function finish(page: Page, name: string) {
  await expectNoAxeViolations(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(
    true,
  );
  await savePrint(page, name);
}

test('treinar-contas-vazio-360', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await page.goto('/arithmetic-practice');
  await expect(page.getByText('Nenhuma conta ainda')).toBeVisible();
  await finish(page, 'treinar-contas-vazio-360');
});

test('treinar-contas-passos-360', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await page.goto('/arithmetic-practice');
  await submit(page, '15 ÷ 2,5');
  const next = page.getByRole('button', { name: 'Próximo passo' });
  await next.click();
  await next.click();
  await page.getByText('Não sei. Me mostra a tabuada do 25').click();
  await expect(page.getByText('25 × 6 = 150')).toBeVisible();
  await finish(page, 'treinar-contas-passos-360');
});

test('treinar-contas-passos-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await page.goto('/arithmetic-practice');
  await submit(page, '208 ÷ 2');
  const next = page.getByRole('button', { name: 'Próximo passo' });
  for (let step = 0; step < 5; step += 1) await next.click();
  await expect(page.getByRole('status')).toContainText('escrevemos 0 no resultado');
  await finish(page, 'treinar-contas-passos-1280-escuro');
});

test('treinar-contas-divisao-por-zero-1280', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'light' });
  await page.goto('/arithmetic-practice');
  await submit(page, '5 ÷ 0');
  await expect(page.getByText('Não se divide por zero')).toBeVisible();
  await finish(page, 'treinar-contas-divisao-por-zero-1280');
});

test('treinar-contas-carregando-360', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  // Retém o módulo da tela: fica o `pendingComponent` da rota.
  await page.route('**/practice-arithmetic-page*', () => undefined);
  await page.goto('/arithmetic-practice');
  await expect(page.getByRole('status').filter({ hasText: 'Carregando' })).toBeVisible();
  await finish(page, 'treinar-contas-carregando-360');
});
