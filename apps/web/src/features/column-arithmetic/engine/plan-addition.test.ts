import { planAddition } from './plan-addition';
import type { ArithmeticStep } from './types';

const PREFIX = 'steps.add.';

function keysOf(steps: ArithmeticStep[]): string[] {
  return steps.map((step) => step.spoken_text_key.replace(PREFIX, ''));
}

function rowText(step: ArithmeticStep | undefined, row: number): string {
  return (step?.cells[row] ?? []).map((cell) => cell.value).join('');
}

describe('planSteps add', () => {
  it('1.036 + 287 adds column by column with carries to give 1.323', () => {
    const steps = planAddition('1.036', '287');
    expect(keysOf(steps)).toEqual([
      'setup',
      'column',
      'column',
      'column',
      'column_single',
      'result',
    ]);
    const firstColumn = steps[1];
    expect(firstColumn?.spoken_params).toEqual({
      top_digit: '6',
      bottom_digit: '7',
      carry_in: '0',
      sum: '13',
      written: '3',
      carry_out: '1',
    });
    const unitsCol = (firstColumn?.cells[0]?.length ?? 0) - 1;
    expect(firstColumn?.cells[0]?.[unitsCol - 1]).toMatchObject({ value: '1', kind: 'carry' });
    const last = steps.at(-1);
    expect(last?.spoken_params.result).toBe('1.323');
    expect(rowText(last, 3)).toBe('1323');
  });

  it('aligns decimal places with zeros before adding', () => {
    const steps = planAddition('2,5', '1,25');
    const keys = keysOf(steps);
    expect(keys.slice(0, 2)).toEqual(['setup', 'align_decimals']);
    expect(steps[1]?.spoken_params).toEqual({ places: '2' });
    expect(keys.indexOf('comma')).toBe(keys.length - 3);
    expect(keys.at(-2)).toBe('column');
    const last = steps.at(-1);
    expect(last?.spoken_params.result).toBe('3,75');
    const resultRow = last?.cells[3] ?? [];
    const unitsCell = resultRow[resultRow.length - 3];
    expect(unitsCell).toMatchObject({ value: '3', comma_after: true });
  });

  it('writes the final carry as a new leading digit', () => {
    const steps = planAddition('95', '7');
    const keys = keysOf(steps);
    expect(keys.slice(-2)).toEqual(['final_carry', 'result']);
    expect(steps.at(-2)?.spoken_params).toEqual({ carry: '1' });
    expect(steps.at(-1)?.spoken_params.result).toBe('102');
  });
});
