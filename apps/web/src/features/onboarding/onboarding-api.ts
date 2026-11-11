import { ApiProblem, apiClient, unwrap } from '../../app/api/client';
import type { components } from '../../app/api/schema';

type Schemas = components['schemas'];
export type Profile = Schemas['ProfileDto'];
export type SessionSummary = Schemas['SessionDto'];

/** O servidor manda o tempo de espera só no cabeçalho `Retry-After`. */
export class RateLimitedProblem extends ApiProblem {
  readonly retryAfterSeconds: number;

  constructor(status: number, body: unknown, retryAfterSeconds: number) {
    super(status, body);
    this.name = 'RateLimitedProblem';
    this.retryAfterSeconds = retryAfterSeconds;
  }
}

interface ApiResult<T> {
  data?: T;
  error?: unknown;
  response: Response;
}

function unwrapWithRetry<T>(result: ApiResult<T>): Promise<T> {
  if (result.response.status === 429) {
    const seconds = Number(result.response.headers.get('Retry-After'));
    return Promise.reject(
      new RateLimitedProblem(429, result.error, Number.isFinite(seconds) ? seconds : 0),
    );
  }
  return unwrap(result);
}

// Respostas 204 não têm corpo: o `unwrap` da TASK-05 exige `data`.
function expectNoContent(result: ApiResult<unknown>): Promise<void> {
  if (!result.response.ok) {
    return Promise.reject(new ApiProblem(result.response.status, result.error));
  }
  return Promise.resolve();
}

export async function fetchSetupStatus() {
  return unwrap(await apiClient.GET('/api/v1/setup'));
}

export async function fetchProfile() {
  return unwrap(await apiClient.GET('/api/v1/account'));
}

export async function fetchSessions() {
  return unwrap(await apiClient.GET('/api/v1/sessions'));
}

export async function createAdminAccount(input: { name: string; email: string; password: string }) {
  const time_zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  return unwrapWithRetry(await apiClient.POST('/api/v1/setup', { body: { ...input, time_zone } }));
}

export async function startTotpSetup() {
  return unwrap(await apiClient.POST('/api/v1/account/totp', { body: { step: 'start' } }));
}

export async function confirmTotp({ code }: { code: string }) {
  return unwrap(await apiClient.POST('/api/v1/account/totp', { body: { step: 'confirm', code } }));
}

export async function signIn(input: { email: string; password: string; totp: string }) {
  return unwrapWithRetry(await apiClient.POST('/api/v1/sessions', { body: input }));
}

export async function signOut(sessionId: string) {
  return expectNoContent(
    await apiClient.DELETE('/api/v1/sessions/{id}', { params: { path: { id: sessionId } } }),
  );
}

export async function saveTargetDate(input: { exam_name: string; date: string }) {
  return expectNoContent(await apiClient.PUT('/api/v1/account/target-date', { body: input }));
}

export async function removeTargetDate() {
  return expectNoContent(await apiClient.DELETE('/api/v1/account/target-date'));
}

const KNOWN_PROBLEMS = new Set([
  'setup_already_done',
  'invalid_credentials',
  'totp_invalid',
  'rate_limited',
]);

/** Chave da mensagem (namespace `onboarding`) e os parâmetros dela para um erro da API. */
export function describeProblem(error: unknown): {
  key: string;
  params: Record<string, number>;
} {
  if (error instanceof RateLimitedProblem) {
    return { key: 'errors.rate_limited', params: { seconds: error.retryAfterSeconds } };
  }
  if (error instanceof ApiProblem && KNOWN_PROBLEMS.has(error.code)) {
    return { key: `errors.${error.code}`, params: {} };
  }
  return { key: 'errors.unknown', params: {} };
}
