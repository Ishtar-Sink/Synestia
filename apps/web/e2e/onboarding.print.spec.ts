import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import {
  invalidCredentials,
  profileOk,
  profileWithoutTarget,
  recoveryCodes,
  setupAlreadyDone,
  totpSecret,
} from './fixtures/onboarding/identity-fixtures';
import { mockApi } from './support/mock-api';
import { VIEWPORTS, expectNoAxeViolations, preparePage, savePrint } from './support/print';

const { mobile, desktop } = VIEWPORTS;

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(new Date('2026-11-10T12:00:00-03:00'));
});

async function capture(page: Page, name: string) {
  await expectNoAxeViolations(page);
  await savePrint(page, name);
}

test('cadastro-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await mockApi(page, {});
  await page.goto('/setup');
  await expect(page.getByRole('heading', { name: 'Boas-vindas ao Synestia' })).toBeVisible();
  await capture(page, 'cadastro-360-claro');
});

test('cadastro-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await mockApi(page, {});
  await page.goto('/setup');
  await expect(page.getByRole('heading', { name: 'Boas-vindas ao Synestia' })).toBeVisible();
  await capture(page, 'cadastro-1280-escuro');
});

test('cadastro-erro-360-escuro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  await mockApi(page, { 'POST /setup': { status: 409, body: setupAlreadyDone } });
  await page.goto('/setup');
  await page.getByLabel('Seu nome').fill('Victor');
  await page.getByLabel('E-mail').fill('victor@exemplo.com');
  await page.getByLabel('Senha').fill('uma-senha-bem-longa');
  await page.getByRole('button', { name: 'Criar a conta' }).click();
  await expect(page.getByText('Esta instância já tem uma conta. Entre com ela.')).toBeVisible();
  await capture(page, 'cadastro-erro-360-escuro');
});

test('totp-1280-claro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'light' });
  await mockApi(page, { 'POST /account/totp': { body: totpSecret } });
  await page.goto('/setup/totp');
  await expect(page.getByRole('img', { name: 'QR code para o app autenticador' })).toBeVisible();
  await capture(page, 'totp-1280-claro');
});

test('totp-carregando-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await mockApi(page, { 'POST /account/totp': { body: totpSecret, delayMs: Infinity } });
  await page.goto('/setup/totp');
  await expect(page.getByRole('status')).toBeVisible();
  await capture(page, 'totp-carregando-360-claro');
});

test('totp-falha-360-escuro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  await mockApi(page, { 'POST /account/totp': { status: 500, body: { code: 'internal' } } });
  await page.goto('/setup/totp');
  await expect(page.getByRole('button', { name: 'Tentar de novo' })).toBeVisible();
  await capture(page, 'totp-falha-360-escuro');
});

test('recuperacao-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await mockApi(page, {});
  await page.route('**/api/v1/account/totp', async (route) => {
    const { step } = route.request().postDataJSON() as { step: string };
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify(step === 'start' ? totpSecret : recoveryCodes),
    });
  });
  await page.goto('/setup/totp');
  await page.getByLabel('Código de 6 números').fill('123456');
  await page.getByRole('button', { name: 'Confirmar e continuar' }).click();
  await expect(page.getByText('Guarde estes códigos de recuperação')).toBeVisible();
  await capture(page, 'recuperacao-1280-escuro');
});

test('login-360-escuro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'dark' });
  await mockApi(page, {});
  await page.goto('/sign-in');
  await expect(page.getByRole('heading', { name: 'Entrar no Synestia' })).toBeVisible();
  await capture(page, 'login-360-escuro');
});

test('login-recusado-1280-claro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'light' });
  await mockApi(page, { 'POST /sessions': { status: 401, body: invalidCredentials } });
  await page.goto('/sign-in');
  await page.getByLabel('E-mail').fill('victor@exemplo.com');
  await page.getByLabel('Senha').fill('senha-errada-mesmo');
  await page.getByLabel('Código do app autenticador').fill('123456');
  await page.getByRole('button', { name: 'Entrar' }).click();
  await expect(page.getByText('E-mail, senha ou código não conferem.')).toBeVisible();
  await capture(page, 'login-recusado-1280-claro');
});

test('data-alvo-360-claro', async ({ page }) => {
  await preparePage(page, { width: mobile.width, theme: 'light' });
  await mockApi(page, { 'GET /account': { body: profileWithoutTarget } });
  await page.goto('/target-date?onboarding=true');
  await expect(page.getByRole('button', { name: 'Não tenho data' })).toBeVisible();
  await capture(page, 'data-alvo-360-claro');
});

test('data-alvo-edicao-1280-escuro', async ({ page }) => {
  await preparePage(page, { width: desktop.width, theme: 'dark' });
  await mockApi(page, { 'GET /account': { body: profileOk } });
  await page.goto('/target-date');
  await expect(page.getByRole('button', { name: 'Remover a data' })).toBeVisible();
  await capture(page, 'data-alvo-edicao-1280-escuro');
});
