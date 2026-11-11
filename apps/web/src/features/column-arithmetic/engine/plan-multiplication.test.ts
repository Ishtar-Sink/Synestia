import { planMultiplication } from './plan-multiplication';
import type { ArithmeticStep } from './types';

const PREFIX = 'steps.multiply.';

function keysOf(steps: ArithmeticStep[]): string[] {
  return steps.map((step) => step.spoken_text_key.replace(PREFIX, ''));
}

function digitsOfRow(step: ArithmeticStep | undefined, row: number): string {
  return (step?.cells[row] ?? [])
    .filter((cell) => cell.kind === 'digit')
    .map((cell) => cell.value)
    .join('');
}

describe('planSteps multiply', () => {
  it('3,5 × 2,5 multiplies 35 × 25 and places two decimal places to give 8,75', () => {
    const steps = planMultiplication('3,5', '2,5');
    expect(keysOf(steps)).toEqual([
      'setup',
      'ignore_commas',
      'digit_product',
      'digit_product',
      'shift_row',
      'digit_product',
      'digit_product',
      'add_partials',
      'column',
      'column',
      'column',
      'place_comma',
      'result',
    ]);
    const last = steps.at(-1);
    expect(digitsOfRow(last, 3)).toBe('175');
    expect(digitsOfRow(last, 4)).toBe('700');
    expect(steps[2]?.spoken_params).toEqual({
      bottom_digit: '5',
      top_digit: '5',
      carry_in: '0',
      product: '25',
      written: '5',
      carry_out: '2',
    });
    const placeComma = steps.find((step) => step.spoken_text_key === `${PREFIX}place_comma`);
    expect(placeComma?.spoken_params).toEqual({
      left_places: '1',
      right_places: '1',
      total_places: '2',
      result: '8,75',
    });
    expect(last?.spoken_params.result).toBe('8,75');
  });

  it('writes carries above the top row and clears them for the next partial row', () => {
    const steps = planMultiplication('47', '36');
    const firstProduct = steps.find((step) => step.spoken_text_key === `${PREFIX}digit_product`);
    const carryRow = firstProduct?.cells[0] ?? [];
    const tensCol = carryRow.length - 2;
    expect(carryRow[tensCol]).toMatchObject({ value: '4', kind: 'carry' });
    const shiftRow = steps.find((step) => step.spoken_text_key === `${PREFIX}shift_row`);
    expect(shiftRow?.cells[0]?.every((cell) => cell.value === '')).toBe(true);
    expect(steps.at(-1)?.spoken_params.result).toBe('1.692');
  });

  it('single-digit multiplier has no partial sum', () => {
    const steps = planMultiplication('123', '3');
    expect(keysOf(steps)).not.toContain('add_partials');
    expect(steps.at(-1)?.spoken_params.result).toBe('369');
  });
});
