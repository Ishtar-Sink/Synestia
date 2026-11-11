import { screen } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { renderScreen } from '../../../test/render-screen';
import { planSteps } from '../engine';
import type { ArithmeticStep } from '../engine';
import { ColumnArithmetic } from './column-arithmetic';

const steps = planSteps('divide', '287', '11');

function render(step: ArithmeticStep) {
  return renderScreen(<ColumnArithmetic step={step} operation="divide" left="287" right="11" />, {
    namespaces: ['column-arithmetic'],
  });
}

function stepAt(index: number): ArithmeticStep {
  const step = steps[index];
  if (!step) throw new Error(`passo ${String(index)} não existe`);
  return step;
}

describe('ColumnArithmetic', () => {
  it('marks the active digits of the step', async () => {
    const { container } = await render(stepAt(2));

    const active = [...container.querySelectorAll('[data-active="true"]')].map(
      (c) => c.textContent,
    );
    expect(active).toEqual(['2', '8']);
    expect(container.querySelectorAll('[data-kind]')).toHaveLength(6);
  });

  it('exposes the spoken text as the figure caption', async () => {
    await render(stepAt(2));

    const figure = screen.getByRole('figure', { name: 'Conta armada: 287 dividido por 11' });
    expect(figure.querySelector('figcaption')).toHaveTextContent(
      '28 é maior que 11. Começamos por ele.',
    );
  });

  it('hides the digit grid from assistive technology', async () => {
    const { container } = await render(stepAt(2));

    expect(container.querySelector('[data-part="grid"]')).toHaveAttribute('aria-hidden', 'true');
  });

  it('shows the divisor and the partial quotient on a division', async () => {
    const { container } = await render(stepAt(6));

    expect(container.querySelector('[data-part="divisor"]')).toHaveTextContent('11');
    expect(container.querySelector('[data-part="quotient"]')).toHaveTextContent('26');
  });

  it('draws the marks of each cell', async () => {
    const step: ArithmeticStep = {
      cells: [
        [
          { value: '1', kind: 'digit', underline: true },
          { value: '2', kind: 'digit', remainder: true },
          { value: '3', kind: 'digit', struck: true },
          { value: '4', kind: 'digit', comma_after: true },
        ],
      ],
      active: [],
      spoken_text_key: 'steps.add.comma',
      spoken_params: {},
    };
    const { container } = await render(step);

    for (const mark of ['underline', 'remainder', 'struck', 'comma-after']) {
      expect(container.querySelectorAll(`[data-${mark}="true"]`)).toHaveLength(1);
    }
  });

  it('has no accessibility violations', async () => {
    const { container } = await render(stepAt(6));

    expect(await axe(container)).toHaveNoViolations();
  });
});
