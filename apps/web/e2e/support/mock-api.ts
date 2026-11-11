import type { Page } from '@playwright/test';

interface MockedRoute {
  status?: number;
  body?: unknown;
  delayMs?: number;
}

/** Responde `/api/v1/**` a partir das fixtures; a chave é "<MÉTODO> <caminho sem /api/v1>". */
export async function mockApi(page: Page, routes: Record<string, MockedRoute>) {
  await page.route('**/api/v1/**', async (route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname.replace(/^\/api\/v1/, '');
    const mocked = routes[`${request.method()} ${path}`];
    if (!mocked) {
      await route.fulfill({
        status: 404,
        contentType: 'application/problem+json',
        body: JSON.stringify({ code: 'not_mocked' }),
      });
      return;
    }
    if (mocked.delayMs === Infinity) return;
    if (mocked.delayMs) await new Promise((resolve) => setTimeout(resolve, mocked.delayMs));
    const status = mocked.status ?? 200;
    await route.fulfill({
      status,
      contentType: status >= 400 ? 'application/problem+json' : 'application/json',
      body: JSON.stringify(mocked.body ?? null),
    });
  });
}
