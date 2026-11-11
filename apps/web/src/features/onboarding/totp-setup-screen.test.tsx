import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { mockFetch } from '../../test/mock-fetch';
import { renderScreen } from '../../test/render-screen';
import { TotpSetupScreen } from './totp-setup-screen';

const secret = {
  status: 200,
  body: {
    secret: 'JBSWY3DPEHPK3PXP',
    otpauth_uri:
      'otpauth://totp/Synestia:victor@exemplo.com?secret=JBSWY3DPEHPK3PXP&issuer=Synestia',
  },
};
const recovery = { status: 200, body: { recovery_codes: ['1111-2222', '3333-4444'] } };

function render() {
  return renderScreen(<TotpSetupScreen />, {
    namespaces: ['onboarding'],
    routePath: '/setup/totp',
  });
}

// As duas etapas do 2FA usam o mesmo endereço: a resposta depende do corpo.
function mockTotp(confirm: { status: number; body: unknown }) {
  const handler = vi.fn(async (input: RequestInfo | URL) => {
    const request = input as Request;
    const body = (await request.json()) as { step: string };
    const route = body.step === 'start' ? secret : confirm;
    return new Response(JSON.stringify(route.body), {
      status: route.status,
      headers: {
        'content-type': route.status >= 400 ? 'application/problem+json' : 'application/json',
      },
    });
  });
  vi.stubGlobal('fetch', handler);
}

async function confirmCode(user: Awaited<ReturnType<typeof renderScreen>>['user']) {
  await user.type(await screen.findByLabelText('Código de 6 números'), '123456');
  await user.click(screen.getByRole('button', { name: 'Confirmar e continuar' }));
}

describe('TotpSetupScreen', () => {
  it('shows the QR code and the manual key', async () => {
    mockFetch({ 'POST /api/v1/account/totp': secret });
    await render();
    expect(
      await screen.findByRole('img', { name: 'QR code para o app autenticador' }),
    ).toBeInTheDocument();
    expect(screen.getByText('JBSWY3DPEHPK3PXP')).toBeInTheDocument();
  });

  it('shows the skeleton while the secret loads', async () => {
    mockFetch({ 'POST /api/v1/account/totp': { ...secret, delayMs: Infinity } });
    await render();
    expect(screen.getByRole('status')).toHaveTextContent('Carregando');
  });

  it('shows the error state when the secret fails', async () => {
    mockFetch({ 'POST /api/v1/account/totp': { status: 500, body: { code: 'internal' } } });
    await render();
    expect(await screen.findByRole('button', { name: 'Tentar de novo' })).toBeInTheDocument();
  });

  it('confirms the code and shows the recovery codes', async () => {
    mockTotp(recovery);
    const { user } = await render();
    await confirmCode(user);
    expect(await screen.findByText('Guarde estes códigos de recuperação')).toBeInTheDocument();
    expect(screen.getByText('1111-2222')).toBeInTheDocument();
  });

  it('shows totp_invalid in a neutral message', async () => {
    mockTotp({ status: 422, body: { code: 'totp_invalid' } });
    const { user } = await render();
    await confirmCode(user);
    expect(
      await screen.findByText(
        'Esse código não confere. Confira a hora do celular e tente o próximo.',
      ),
    ).toBeInTheDocument();
  });

  it('continues to the target date after the recovery codes', async () => {
    mockTotp(recovery);
    const { user } = await render();
    await confirmCode(user);
    await user.click(await screen.findByRole('button', { name: 'Já guardei, continuar' }));
    expect(await screen.findByTestId('navigated')).toHaveTextContent('/target-date');
  });

  it('has no axe violations', async () => {
    mockFetch({ 'POST /api/v1/account/totp': secret });
    const { container } = await render();
    await screen.findByRole('img', { name: 'QR code para o app autenticador' });
    expect(await axe(container)).toHaveNoViolations();
  });
});
