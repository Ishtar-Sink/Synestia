import { screen, within } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { FocusLayout } from './focus-layout';
import { renderScreen } from '../test/render-screen';

function layout(props: { hasPendingAnswer?: boolean; onExit?: () => void } = {}) {
  return (
    <FocusLayout
      title="Divisão na chave"
      position={{ current: 3, total: 8 }}
      progress={{ value: 3, max: 8, label: 'Progresso da lição' }}
      hasPendingAnswer={props.hasPendingAnswer}
      onExit={props.onExit ?? (() => undefined)}
      action={<button type="button">Continuar</button>}
    >
      <p>Conteúdo</p>
    </FocusLayout>
  );
}

describe('FocusLayout', () => {
  it('shows the FocusHeader with title, position and progress', async () => {
    await renderScreen(layout());
    expect(screen.getByRole('heading', { level: 1, name: 'Divisão na chave' })).toBeInTheDocument();
    expect(screen.getByText('3/8')).toBeInTheDocument();
    expect(screen.getByRole('progressbar', { name: 'Progresso da lição' })).toBeInTheDocument();
  });

  it('keeps the primary action in the fixed footer', async () => {
    await renderScreen(layout());
    expect(screen.getByRole('contentinfo')).toContainElement(
      screen.getByRole('button', { name: 'Continuar' }),
    );
  });

  it('exits directly without a pending answer', async () => {
    const onExit = vi.fn();
    const { user } = await renderScreen(layout({ onExit }));
    await user.click(screen.getByRole('button', { name: 'Sair' }));
    expect(onExit).toHaveBeenCalledOnce();
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
  });

  it('asks for confirmation with a pending answer', async () => {
    const onExit = vi.fn();
    const { user } = await renderScreen(layout({ hasPendingAnswer: true, onExit }));
    await user.click(screen.getByRole('button', { name: 'Sair' }));
    expect(onExit).not.toHaveBeenCalled();
    const dialog = await screen.findByRole('alertdialog');
    expect(dialog).toHaveTextContent('Sair sem responder?');
    await user.click(within(dialog).getByRole('button', { name: 'Sair' }));
    expect(onExit).toHaveBeenCalledOnce();
  });

  it('stays when the confirmation is cancelled', async () => {
    const onExit = vi.fn();
    const { user } = await renderScreen(layout({ hasPendingAnswer: true, onExit }));
    await user.click(screen.getByRole('button', { name: 'Sair' }));
    await user.click(await screen.findByRole('button', { name: 'Continuar aqui' }));
    expect(onExit).not.toHaveBeenCalled();
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
  });

  it('has no axe violations', async () => {
    const { container } = await renderScreen(layout());
    expect(await axe(container)).toHaveNoViolations();
  });
});
