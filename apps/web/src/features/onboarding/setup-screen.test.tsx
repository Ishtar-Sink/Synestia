import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { mockFetch } from '../../test/mock-fetch';
import { renderScreen } from '../../test/render-screen';
import { SetupScreen } from './setup-screen';

const created = { status: 201, body: { session_id: 'abc', totp_verified: false } };

async function fillForm(user: Awaited<ReturnType<typeof renderScreen>>['user'], password: string) {
  await user.type(screen.getByLabelText('Seu nome'), 'Victor');
  await user.type(screen.getByLabelText('E-mail'), 'victor@exemplo.com');
  await user.type(screen.getByLabelText('Senha'), password);
  await user.click(screen.getByRole('button', { name: 'Criar a conta' }));
}

function render() {
  return renderScreen(<SetupScreen />, { namespaces: ['onboarding'], routePath: '/setup' });
}

describe('SetupScreen', () => {
  it('creates the admin account with name, email and password', async () => {
    const fetchMock = mockFetch({ 'POST /api/v1/setup': created });
    const { user } = await render();

    await fillForm(user, 'uma-senha-bem-longa');

    expect(await screen.findByTestId('navigated')).toHaveTextContent('/setup/totp');
    const request = fetchMock.mock.calls[0]?.[0] as Request;
    expect(await request.json()).toEqual({
      name: 'Victor',
      email: 'victor@exemplo.com',
      password: 'uma-senha-bem-longa',
      time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    });
  });

  it('requires a password with at least 12 characters', async () => {
    const fetchMock = mockFetch({});
    const { user } = await render();

    await fillForm(user, 'curta');

    expect(
      await screen.findByText('A senha precisa de pelo menos 12 caracteres.'),
    ).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('disables the button while creating the account', async () => {
    mockFetch({ 'POST /api/v1/setup': { ...created, delayMs: Infinity } });
    const { user } = await render();

    await fillForm(user, 'uma-senha-bem-longa');

    const button = await screen.findByRole('button', { name: /Criando a conta/ });
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute('aria-busy', 'true');
  });

  it('shows setup_already_done with a link to sign in', async () => {
    mockFetch({ 'POST /api/v1/setup': { status: 409, body: { code: 'setup_already_done' } } });
    const { user } = await render();

    await fillForm(user, 'uma-senha-bem-longa');

    expect(
      await screen.findByText('Esta instância já tem uma conta. Entre com ela.'),
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Entrar com a conta existente' })).toHaveAttribute(
      'href',
      '/sign-in',
    );
  });

  it('has no axe violations', async () => {
    mockFetch({});
    const { container } = await render();
    expect(await axe(container)).toHaveNoViolations();
  });
});
