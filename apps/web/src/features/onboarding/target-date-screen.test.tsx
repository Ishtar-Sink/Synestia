import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { mockFetch } from '../../test/mock-fetch';
import type { MockRoute } from '../../test/mock-fetch';
import { renderScreen } from '../../test/render-screen';
import { TargetDateScreen } from './target-date-screen';

const profile = {
  name: 'Victor',
  email: 'victor@exemplo.com',
  time_zone: 'America/Sao_Paulo',
  session_idle_minutes: 5,
  target_exam_name: null as string | null,
  target_date: null as string | null,
};
const withTarget = { ...profile, target_exam_name: 'IFRS 2027/1', target_date: '2026-12-06' };
// O `mockFetch` sempre manda corpo, e um 204 com corpo é recusado pelo `Response`.
const noContent: MockRoute = { status: 200 };

function render(url = '/target-date?onboarding=true') {
  return renderScreen(<TargetDateScreen />, {
    namespaces: ['onboarding'],
    routePath: '/target-date',
    url,
  });
}

type User = Awaited<ReturnType<typeof render>>['user'];

async function pickDay(user: User, day: string, nextMonth = false) {
  await user.click(await screen.findByRole('button', { name: /Data da prova/ }));
  if (nextMonth) await user.click(screen.getByRole('button', { name: 'Próximo mês' }));
  await user.click(screen.getByRole('button', { name: day }));
}

function sentBody(fetchMock: ReturnType<typeof mockFetch>, method: string) {
  const call = fetchMock.mock.calls.find(([input]) => (input as Request).method === method);
  return (call?.[0] as Request).json();
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date('2026-11-10T12:00:00-03:00'));
});

afterEach(() => {
  vi.useRealTimers();
});

describe('TargetDateScreen', () => {
  it('saves the target date and the exam name', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/account': { status: 200, body: profile },
      'PUT /api/v1/account/target-date': noContent,
    });
    const { user } = await render();

    await pickDay(user, '6 de dezembro de 2026', true);
    await user.type(screen.getByLabelText('Qual prova'), 'IFRS 2027/1');
    await user.click(screen.getByRole('button', { name: 'Continuar' }));

    expect(await screen.findByTestId('navigated')).toHaveTextContent('/');
    expect(await sentBody(fetchMock, 'PUT')).toEqual({
      exam_name: 'IFRS 2027/1',
      date: '2026-12-06',
    });
  });

  it('changes an existing date', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/account': { status: 200, body: withTarget },
      'PUT /api/v1/account/target-date': noContent,
    });
    const { user } = await render('/target-date');

    expect(await screen.findByLabelText('Qual prova')).toHaveValue('IFRS 2027/1');
    await pickDay(user, '13 de dezembro de 2026');
    await user.click(screen.getByRole('button', { name: 'Salvar' }));

    expect(await screen.findByText('Data salva.')).toBeInTheDocument();
    expect(await sentBody(fetchMock, 'PUT')).toEqual({
      exam_name: 'IFRS 2027/1',
      date: '2026-12-13',
    });
  });

  it('removes the date', async () => {
    const fetchMock = mockFetch({
      'GET /api/v1/account': { status: 200, body: withTarget },
      'DELETE /api/v1/account/target-date': noContent,
    });
    const { user } = await render('/target-date');

    await user.click(await screen.findByRole('button', { name: 'Remover a data' }));

    expect(await screen.findByText('Data removida.')).toBeInTheDocument();
    expect(fetchMock.mock.calls.some(([input]) => (input as Request).method === 'DELETE')).toBe(
      true,
    );
  });

  it('skips without a date during onboarding', async () => {
    const fetchMock = mockFetch({ 'GET /api/v1/account': { status: 200, body: profile } });
    const { user } = await render();

    await user.click(await screen.findByRole('button', { name: 'Não tenho data' }));

    expect(await screen.findByTestId('navigated')).toHaveTextContent('/');
    expect(fetchMock.mock.calls.every(([input]) => (input as Request).method === 'GET')).toBe(true);
  });

  it('refuses a past date', async () => {
    mockFetch({ 'GET /api/v1/account': { status: 200, body: profile } });
    const { user } = await render();

    await pickDay(user, '9 de novembro de 2026');
    await user.type(screen.getByLabelText('Qual prova'), 'IFRS 2027/1');
    await user.click(screen.getByRole('button', { name: 'Continuar' }));

    expect(await screen.findByText('Escolha hoje ou uma data depois de hoje.')).toBeInTheDocument();
  });

  it('requires the exam name', async () => {
    mockFetch({ 'GET /api/v1/account': { status: 200, body: profile } });
    const { user } = await render();

    await pickDay(user, '6 de dezembro de 2026', true);
    await user.click(screen.getByRole('button', { name: 'Continuar' }));

    expect(await screen.findByText('Preencha este campo.')).toBeInTheDocument();
  });

  it('has no axe violations', async () => {
    mockFetch({ 'GET /api/v1/account': { status: 200, body: withTarget } });
    const { container } = await render('/target-date');
    await screen.findByLabelText('Qual prova');
    expect(await axe(container)).toHaveNoViolations();
  });
});
