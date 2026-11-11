import { vi } from 'vitest';

export interface MockRoute {
  status: number;
  body?: unknown;
  delayMs?: number;
  contentType?: string;
}

/** Simula `fetch` por "<MÉTODO> <caminho>"; rota não declarada falha o teste. */
export function mockFetch(routes: Record<string, MockRoute>) {
  const handler = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const request = input instanceof Request ? input : new Request(input, init);
    const key = `${request.method} ${new URL(request.url, 'http://localhost').pathname}`;
    const route = routes[key];
    if (!route) throw new Error(`unmatched request: ${key}`);
    if (route.delayMs === Infinity) return new Promise<Response>(() => undefined);
    if (route.delayMs) await new Promise((resolve) => setTimeout(resolve, route.delayMs));
    const contentType =
      route.contentType ?? (route.status >= 400 ? 'application/problem+json' : 'application/json');
    return new Response(JSON.stringify(route.body ?? null), {
      status: route.status,
      headers: { 'content-type': contentType },
    });
  });
  vi.stubGlobal('fetch', handler);
  return handler;
}
