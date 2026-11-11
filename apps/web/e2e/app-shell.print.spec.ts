import { expect, test } from '@playwright/test';
import { profileOk } from './fixtures/onboarding/identity-fixtures';
import { mockApi } from './support/mock-api';
import { VIEWPORTS, expectNoAxeViolations, preparePage, savePrint } from './support/print';

const { mobile, desktop } = VIEWPORTS;

// A guarda de sessão do shell consulta a conta antes de abrir qualquer tela.
test.beforeEach(async ({ page }) => {
  await mockApi(page, { 'GET /account': { body: profileOk } });
});

test('shell-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await page.goto('/');
  await expectNoAxeViolations(page);
  await savePrint(page, 'shell-360-claro');
});

test('shell-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await page.goto('/study');
  await expectNoAxeViolations(page);
  await savePrint(page, 'shell-1280-escuro');
});

test('menu-conta-1280-claro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'light' });
  await page.goto('/');
  await page.getByRole('button', { name: 'Menu da conta' }).click();
  await expect(page.getByRole('menu')).toBeVisible();
  await expectNoAxeViolations(page);
  await savePrint(page, 'menu-conta-1280-claro');
});

test('menu-conta-360-escuro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  await page.goto('/');
  await page.getByRole('button', { name: 'Menu da conta' }).click();
  await expect(page.getByRole('menu')).toBeVisible();
  await expectNoAxeViolations(page);
  await savePrint(page, 'menu-conta-360-escuro');
});

test('foco-titulo-longo-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await page.goto('/__preview/focus');
  await expectNoAxeViolations(page);
  await savePrint(page, 'foco-titulo-longo-360-claro');
});

test('foco-confirmacao-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await page.goto('/__preview/focus?pending=true');
  await page.getByRole('button', { name: 'Sair' }).click();
  await page.getByRole('alertdialog').waitFor();
  await expectNoAxeViolations(page);
  await savePrint(page, 'foco-confirmacao-1280-escuro');
});

test('estado-vazio-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await page.goto('/__preview/states/empty');
  await expectNoAxeViolations(page);
  await savePrint(page, 'estado-vazio-360-claro');
});

test('estado-carregando-360-escuro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  await page.goto('/__preview/states/loading');
  await expectNoAxeViolations(page);
  await savePrint(page, 'estado-carregando-360-escuro');
});

test('estado-erro-1280-claro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'light' });
  await page.goto('/__preview/states/error');
  await expectNoAxeViolations(page);
  await savePrint(page, 'estado-erro-1280-claro');
});
