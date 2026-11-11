import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { mockFetch } from '../../test/mock-fetch';
import { renderScreen } from '../../test/render-screen';
import { SignInScreen } from './sign-in-screen';

const created = { status: 201, body: { session_id: 'abc', totp_verified: true } };

function render() {
  return renderScreen(<SignInScreen />, { namespaces: ['onboarding'], routePath: '/sign-in' });
}

async function signIn(user: Awaited<ReturnType<typeof renderScreen>>['user']) {
  await user.type(screen.getByLabelText('E-mail'), 'victor@exemplo.com');
  await user.type(screen.getByLabelText('Senha'), 'uma-senha-bem-longa');
  await user.type(screen.getByLabelText('Código do app autenticador'), '123456');
  await user.click(screen.getByRole('button', { name: 'Entrar' }));
}

describe('SignInScreen', () => {
  it('signs in with email, password and TOTP code', async () => {
    const fetchMock = mockFetch({ 'POST /api/v1/sessions': created });
    const { user } = await render();

    await signIn(user);

    expect(await screen.findByTestId('navigated')).toHaveTextContent('/');
    const request = fetchMock.mock.calls[0]?.[0] as Request;
    expect(await request.json()).toEqual({
      email: 'victor@exemplo.com',
      password: 'uma-senha-bem-longa',
      totp: '123456',
    });
  });

  it('shows the same message for any wrong credential', async () => {
    mockFetch({ 'POST /api/v1/sessions': { status: 401, body: { code: 'invalid_credentials' } } });
    const { user } = await render();

    await signIn(user);

    expect(await screen.findByText('E-mail, senha ou código não conferem.')).toBeInTheDocument();
  });

  it('shows the wait time when rate limited', async () => {
    // O `mockFetch` não manda cabeçalhos, e o tempo de espera vem só no `Retry-After`.
    vi.stubGlobal(
      'fetch',
      vi.fn(() =>
        Promise.resolve(
          new Response(JSON.stringify({ code: 'rate_limited' }), {
            status: 429,
            headers: { 'content-type': 'application/problem+json', 'Retry-After': '30' },
          }),
        ),
      ),
    );
    const { user } = await render();

    await signIn(user);

    expect(
      await screen.findByText('Muitas tentativas. Espere 30 segundos e tente de novo.'),
    ).toBeInTheDocument();
  });

  it('disables the button while signing in', async () => {
    mockFetch({ 'POST /api/v1/sessions': { ...created, delayMs: Infinity } });
    const { user } = await render();

    await signIn(user);

    expect(await screen.findByRole('button', { name: 'Entrar' })).toBeDisabled();
  });

  it('has no axe violations', async () => {
    mockFetch({});
    const { container } = await render();
    expect(await axe(container)).toHaveNoViolations();
  });
});
