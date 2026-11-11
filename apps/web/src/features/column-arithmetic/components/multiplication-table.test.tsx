import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { renderScreen } from '../../../test/render-screen';
import { MultiplicationTable } from './multiplication-table';

function render(factor: string) {
  return renderScreen(<MultiplicationTable factor={factor} />, {
    namespaces: ['column-arithmetic'],
  });
}

describe('MultiplicationTable', () => {
  it('starts closed and opens on demand', async () => {
    const { user } = await render('11');

    const summary = screen.getByText('Não sei. Me mostra a tabuada do 11');
    expect(screen.getByText('11 × 6 = 66')).not.toBeVisible();

    await user.click(summary);

    for (let multiplier = 1; multiplier <= 10; multiplier += 1) {
      const row = `11 × ${String(multiplier)} = ${String(11 * multiplier)}`;
      expect(screen.getByText(row)).toBeVisible();
    }
  });

  it('formats decimal factors in pt-BR', async () => {
    const { user } = await render('2,5');

    await user.click(screen.getByText('Não sei. Me mostra a tabuada do 2,5'));

    expect(screen.getByText('2,5 × 4 = 10')).toBeVisible();
    expect(screen.getByText('2,5 × 3 = 7,5')).toBeVisible();
  });

  it('has no accessibility violations', async () => {
    const { container } = await render('11');

    expect(await axe(container)).toHaveNoViolations();
  });
});
