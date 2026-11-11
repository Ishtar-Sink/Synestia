import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { renderScreen } from '../../../test/render-screen';
import { planSteps } from '../engine';
import { PracticeArithmeticPage } from './practice-arithmetic-page';

function render() {
  return renderScreen(<PracticeArithmeticPage />, { namespaces: ['column-arithmetic'] });
}

async function submit(user: Awaited<ReturnType<typeof render>>['user'], expression: string) {
  const input = screen.getByLabelText('Sua conta');
  await user.clear(input);
  await user.type(input, expression);
  await user.click(screen.getByRole('button', { name: 'Montar a conta' }));
}

describe('PracticeArithmeticPage', () => {
  it('shows the empty state before any expression', async () => {
    await render();

    expect(screen.getByText('Nenhuma conta ainda')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Digite uma conta acima para ver cada passo, com o algarismo da vez em destaque.',
      ),
    ).toBeInTheDocument();
  });

  it('walks through 15 ÷ 2,5 with the engine steps', async () => {
    const { user } = await render();

    await submit(user, '15 ÷ 2,5');

    const total = planSteps('divide', '15', '2,5').length;
    expect(screen.getByRole('figure', { name: 'Conta armada: 15 dividido por 2,5' })).toBeVisible();
    expect(screen.getByText(`Passo 1 de ${String(total)}`)).toBeVisible();
  });

  it('explains division by zero without opening steps', async () => {
    const { user } = await render();

    await submit(user, '5 ÷ 0');

    expect(screen.getByRole('status', { name: 'Não se divide por zero' })).toBeVisible();
    expect(screen.queryByRole('figure')).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Próximo passo' })).not.toBeInTheDocument();
  });

  it('explains an expression it cannot read', async () => {
    const { user } = await render();

    await submit(user, 'abc');
    expect(
      screen.getByRole('status', { name: 'Não deu para montar essa conta' }),
    ).toHaveTextContent('Use dois números e um sinal: ÷, ×, + ou −. A vírgula separa os decimais.');

    await submit(user, '287 − 1.000');
    expect(
      screen.getByRole('status', { name: 'Não deu para montar essa conta' }),
    ).toHaveTextContent(
      'O primeiro número precisa ser maior ou igual ao segundo para armar a subtração.',
    );
  });

  it('submits with the Enter key', async () => {
    const { user } = await render();

    await user.type(screen.getByLabelText('Sua conta'), '208 ÷ 2{Enter}');

    expect(screen.getByRole('figure', { name: 'Conta armada: 208 dividido por 2' })).toBeVisible();
  });

  it('has no accessibility violations', async () => {
    const { user, container } = await render();
    expect(await axe(container)).toHaveNoViolations();

    await submit(user, '15 ÷ 2,5');

    expect(await axe(container)).toHaveNoViolations();
  });
});
