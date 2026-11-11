import { QueryClient } from '@tanstack/react-query';
import { mockFetch } from '../../test/mock-fetch';
import { requireSession } from './session-guard';

const unauthenticated = { status: 401, body: { code: 'unauthenticated' } };
const profile = {
  name: 'Victor',
  email: 'victor@exemplo.com',
  time_zone: 'America/Sao_Paulo',
  session_idle_minutes: 5,
  target_exam_name: null,
  target_date: null,
};

function context() {
  return { queryClient: new QueryClient({ defaultOptions: { queries: { retry: false } } }) };
}

describe('requireSession', () => {
  it('redirects to setup when the instance has no account', async () => {
    mockFetch({
      'GET /api/v1/account': unauthenticated,
      'GET /api/v1/setup': { status: 200, body: { needed: true } },
    });

    await expect(requireSession({ context: context() })).rejects.toMatchObject({
      options: { to: '/setup' },
    });
  });

  it('redirects to sign-in without a session', async () => {
    mockFetch({
      'GET /api/v1/account': unauthenticated,
      'GET /api/v1/setup': { status: 200, body: { needed: false } },
    });

    await expect(requireSession({ context: context() })).rejects.toMatchObject({
      options: { to: '/sign-in' },
    });
  });

  it('redirects to TOTP setup without 2FA', async () => {
    mockFetch({ 'GET /api/v1/account': { status: 403, body: { code: 'totp_required' } } });

    await expect(requireSession({ context: context() })).rejects.toMatchObject({
      options: { to: '/setup/totp' },
    });
  });

  it('returns the account and signOut of the current session', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/account': { status: 200, body: profile },
      'GET /api/v1/sessions': {
        status: 200,
        body: [
          { id: 'other', current: false, created_at: '', last_seen_at: '' },
          { id: 'mine', current: true, created_at: '', last_seen_at: '' },
        ],
      },
      // O `mockFetch` sempre manda corpo, e um 204 com corpo é recusado pelo `Response`.
      'DELETE /api/v1/sessions/mine': { status: 200 },
    });

    const session = await requireSession({ context: context() });
    expect(session.account).toEqual({ name: 'Victor' });

    await session.signOut();
    const methods = fetchMock.mock.calls.map(([input]) => {
      const request = input as Request;
      return `${request.method} ${new URL(request.url).pathname}`;
    });
    expect(methods).toContain('DELETE /api/v1/sessions/mine');
  });

  it('rethrows server failures', async () => {
    mockFetch({ 'GET /api/v1/account': { status: 500, body: { code: 'internal' } } });

    await expect(requireSession({ context: context() })).rejects.toMatchObject({
      code: 'internal',
    });
  });
});
