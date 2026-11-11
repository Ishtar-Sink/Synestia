import { expect, test } from '@playwright/test';
import type { Page, Route } from '@playwright/test';
import {
  profileOk,
  profileWithoutTarget,
  recoveryCodes,
  sessionCreated,
  sessionsOk,
  setupDone,
  setupNeeded,
  totpSecret,
  unauthenticated,
} from './fixtures/onboarding/identity-fixtures';
import { mockApi } from './support/mock-api';

function json(route: Route, status: number, body: unknown) {
  return route.fulfill({
    status,
    contentType: status >= 400 ? 'application/problem+json' : 'application/json',
    body: JSON.stringify(body),
  });
}

/** `GET /account` muda de resposta ao longo do fluxo: 401 até a sessão existir, depois a conta. */
async function mockAccount(page: Page, signedIn: () => boolean, profile: unknown) {
  await page.route('**/api/v1/account', (route) =>
    signedIn() ? json(route, 200, profile) : json(route, 401, unauthenticated),
  );
}

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(new Date('2026-11-10T12:00:00-03:00'));
});

test('first access creates the account, configures TOTP and sets the target date', async ({
  page,
}) => {
  let totpConfirmed = false;
  await mockApi(page, {
    'GET /setup': { body: setupNeeded },
    'POST /setup': { status: 201, body: sessionCreated },
    'PUT /account/target-date': { status: 200 },
  });
  await mockAccount(page, () => totpConfirmed, profileWithoutTarget);
  await page.route('**/api/v1/account/totp', async (route) => {
    const body = route.request().postDataJSON() as { step: string };
    if (body.step === 'confirm') totpConfirmed = true;
    await json(route, 200, body.step === 'start' ? totpSecret : recoveryCodes);
  });

  await page.goto('/');
  await expect(page).toHaveURL(/\/setup$/);
  await page.getByLabel('Seu nome').fill('Victor');
  await page.getByLabel('E-mail').fill('victor@exemplo.com');
  await page.getByLabel('Senha').fill('uma-senha-bem-longa');
  const setupRequest = page.waitForRequest('**/api/v1/setup');
  await page.getByRole('button', { name: 'Criar a conta' }).click();
  expect((await setupRequest).postDataJSON()).toEqual({
    name: 'Victor',
    email: 'victor@exemplo.com',
    password: 'uma-senha-bem-longa',
    time_zone: 'America/Sao_Paulo',
  });

  await expect(page).toHaveURL(/\/setup\/totp$/);
  await expect(page.getByRole('img', { name: 'QR code para o app autenticador' })).toBeVisible();
  await page.getByLabel('Código de 6 números').fill('123456');
  await page.getByRole('button', { name: 'Confirmar e continuar' }).click();
  await expect(page.getByText('4F7K-2M9Q')).toBeVisible();
  await page.getByRole('button', { name: 'Já guardei, continuar' }).click();

  await expect(page).toHaveURL(/\/target-date\?onboarding=true$/);
  await page.getByRole('button', { name: /Data da prova/ }).click();
  await page.getByRole('button', { name: 'Próximo mês' }).click();
  await page.getByRole('button', { name: '6 de dezembro de 2026', exact: true }).click();
  await page.getByLabel('Qual prova').fill('IFRS 2027/1');
  const targetRequest = page.waitForRequest('**/api/v1/account/target-date');
  await page.getByRole('button', { name: 'Continuar' }).click();
  expect((await targetRequest).postDataJSON()).toEqual({
    exam_name: 'IFRS 2027/1',
    date: '2026-12-06',
  });

  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('link', { name: 'Hoje' }).first()).toBeVisible();
});

test('skips the target date', async ({ page }) => {
  await mockApi(page, { 'GET /account': { body: profileWithoutTarget } });

  await page.goto('/target-date?onboarding=true');
  await page.getByRole('button', { name: 'Não tenho data' }).click();

  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('link', { name: 'Hoje' }).first()).toBeVisible();
});

test('signs in with email, password and TOTP code', async ({ page }) => {
  let signedIn = false;
  await mockApi(page, {
    'GET /setup': { body: setupDone },
    'GET /sessions': { body: sessionsOk },
  });
  await mockAccount(page, () => signedIn, profileOk);
  await page.route('**/api/v1/sessions', async (route) => {
    if (route.request().method() !== 'POST') return route.fallback();
    signedIn = true;
    return json(route, 201, { ...sessionCreated, totp_verified: true });
  });

  await page.goto('/');
  await expect(page).toHaveURL(/\/sign-in$/);
  await page.getByLabel('E-mail').fill('victor@exemplo.com');
  await page.getByLabel('Senha').fill('uma-senha-bem-longa');
  await page.getByLabel('Código do app autenticador').fill('123456');
  await page.getByRole('button', { name: 'Entrar' }).click();

  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('button', { name: 'Menu da conta' })).toContainText('Victor');
});
