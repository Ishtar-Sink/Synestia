import createClient from 'openapi-fetch';
import type { paths } from './schema';

// O servidor confere a origem da requisição (cabeçalho `Origin`, que o navegador já envia nas
// requisições que alteram dados), então o cliente não precisa de cookie nem de cabeçalho de CSRF.
export const apiClient = createClient<paths>({
  baseUrl: '/api/v1',
  credentials: 'same-origin',
  // Por função, para o `mockFetch` dos testes valer mesmo depois da criação do cliente.
  fetch: (request) => globalThis.fetch(request),
});

interface ProblemBody {
  code?: unknown;
  detail?: unknown;
}

export class ApiProblem extends Error {
  readonly status: number;
  readonly code: string;
  readonly detail: string | undefined;
  readonly body: unknown;

  constructor(status: number, body: unknown) {
    const problem = (typeof body === 'object' && body !== null ? body : {}) as ProblemBody;
    const code = typeof problem.code === 'string' ? problem.code : 'unknown';
    super(code);
    this.name = 'ApiProblem';
    this.status = status;
    this.code = code;
    this.detail = typeof problem.detail === 'string' ? problem.detail : undefined;
    this.body = body;
  }
}

export function unwrap<T>(result: { data?: T; error?: unknown; response: Response }): Promise<T> {
  if (result.error !== undefined || result.data === undefined) {
    return Promise.reject(new ApiProblem(result.response.status, result.error));
  }
  return Promise.resolve(result.data);
}
