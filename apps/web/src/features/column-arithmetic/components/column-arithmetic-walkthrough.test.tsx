import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { renderScreen } from '../../../test/render-screen';
import { planSteps } from '../engine';
import type { Operation } from '../engine';
import { ColumnArithmeticWalkthrough } from './column-arithmetic-walkthrough';

const steps = planSteps('divide', '287', '11');

function render(operation: Operation = 'divide', left = '287', right = '11') {
  return renderScreen(
    <ColumnArithmeticWalkthrough operation={operation} left={left} right={right} />,
    { namespaces: ['column-arithmetic'] },
  );
}

function activeCells(container: HTMLElement): string[] {
  return [...container.querySelectorAll('[data-active="true"]')].map(
    (cell) => `${cell.getAttribute('data-row') ?? ''}-${cell.getAttribute('data-col') ?? ''}`,
  );
}

describe('ColumnArithmeticWalkthrough', () => {
  it('starts at the first step and disables previous', async () => {
    await render();

    expect(screen.getByText(`Passo 1 de ${String(steps.length)}`)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Passo anterior' })).toBeDisabled();
  });

  it('announces each step in a polite live region', async () => {
    const { user } = await render();
    const next = screen.getByRole('button', { name: 'Próximo passo' });

    await user.click(next);

    const status = screen.getByRole('status');
    expect(status).toHaveAttribute('aria-live', 'polite');
    expect(status).toHaveTextContent('2 é menor que 11. Não cabe: juntamos o próximo algarismo.');
    for (let index = 2; index < steps.length; index += 1) await user.click(next);
    expect(next).toBeDisabled();
    expect(
      screen.getByText(`Passo ${String(steps.length)} de ${String(steps.length)}`),
    ).toBeVisible();
  });

  it('moves the highlight to the active digit of each step', async () => {
    const { user, container } = await render();
    const next = screen.getByRole('button', { name: 'Próximo passo' });

    for (const step of steps) {
      expect(activeCells(container)).toEqual(
        step.active.map((ref) => `${String(ref.row)}-${String(ref.col)}`),
      );
      if (!next.hasAttribute('disabled')) await user.click(next);
    }
  });

  it('offers the divisor table only on a division', async () => {
    const division = await render();
    expect(screen.getByText('Não sei. Me mostra a tabuada do 11')).toBeInTheDocument();
    division.unmount();

    await render('add', '1.036', '287');

    expect(screen.queryByText(/tabuada/)).not.toBeInTheDocument();
  });

  it('has no accessibility violations', async () => {
    const { container } = await render();

    expect(await axe(container)).toHaveNoViolations();
  });
});
