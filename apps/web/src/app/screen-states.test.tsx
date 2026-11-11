import { axe } from 'vitest-axe';
import { screen } from '@testing-library/react';
import { ApiProblem } from './api/client';
import { ScreenState, UpcomingScreen } from './screen-states';
import { renderScreen } from '../test/render-screen';

const refetch = vi.fn();
const empty = { title: 'Nada por aqui ainda', description: 'Explicação do vazio.' };

function states() {
  return {
    pending: { status: 'pending', data: undefined, error: null, refetch } as const,
    error: { status: 'error', data: undefined, error: new ApiProblem(500, {}), refetch } as const,
    empty: { status: 'success', data: [] as string[], error: null, refetch } as const,
    data: { status: 'success', data: ['a'] as string[], error: null, refetch } as const,
  };
}

describe('ScreenState', () => {
  it('shows the empty state with an explanation', async () => {
    await renderScreen(
      <ScreenState query={states().empty} isEmpty={(d) => d.length === 0} empty={empty}>
        {() => <p>conteudo</p>}
      </ScreenState>,
    );
    expect(screen.getByText('Nada por aqui ainda')).toBeInTheDocument();
    expect(screen.getByText('Explicação do vazio.')).toBeInTheDocument();
  });

  it('shows the skeleton while loading', async () => {
    await renderScreen(<ScreenState query={states().pending}>{() => <p>x</p>}</ScreenState>);
    expect(screen.getByRole('status')).toHaveAttribute('aria-busy', 'true');
    expect(screen.getByText('Carregando')).toBeInTheDocument();
  });

  it('shows the error state with retry', async () => {
    const { user } = await renderScreen(
      <ScreenState query={states().error}>{() => <p>x</p>}</ScreenState>,
    );
    expect(screen.getByRole('alert')).toHaveTextContent('Não foi possível carregar.');
    expect(screen.getByText(/Algo deu errado do nosso lado/)).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Tentar de novo' }));
    expect(refetch).toHaveBeenCalled();
  });

  it('renders the content when there is data', async () => {
    await renderScreen(
      <ScreenState query={states().data} isEmpty={(d) => d.length === 0} empty={empty}>
        {(data) => <p>{data.join(',')}</p>}
      </ScreenState>,
    );
    expect(screen.getByText('a')).toBeInTheDocument();
  });

  it('has no axe violations in each state', async () => {
    for (const query of [states().pending, states().error, states().empty]) {
      const { container, unmount } = await renderScreen(
        <main>
          <ScreenState query={query} isEmpty={(d) => d.length === 0} empty={empty}>
            {() => <p>x</p>}
          </ScreenState>
        </main>,
      );
      expect(await axe(container)).toHaveNoViolations();
      unmount();
    }
  });
});

describe('UpcomingScreen', () => {
  it('explains that the area comes soon', async () => {
    await renderScreen(<UpcomingScreen />);
    expect(screen.getByText('Esta área chega em breve')).toBeInTheDocument();
  });
});
