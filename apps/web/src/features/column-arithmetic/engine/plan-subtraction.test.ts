import { planSubtraction } from './plan-subtraction';
import { ColumnArithmeticInputError, type ArithmeticStep } from './types';

const PREFIX = 'steps.subtract.';

function keysOf(steps: ArithmeticStep[]): string[] {
  return steps.map((step) => step.spoken_text_key.replace(PREFIX, ''));
}

describe('planSteps subtract', () => {
  it('1.000 − 287 borrows across zeros to give 713', () => {
    const steps = planSubtraction('1.000', '287');
    expect(keysOf(steps)).toEqual([
      'setup',
      'borrow_across_zeros',
      'column',
      'column',
      'column',
      'leading_zero',
      'result',
    ]);
    const borrow = steps[1];
    expect(borrow?.spoken_params).toEqual({
      from_digit: '1',
      from_new: '0',
      zeros: '2',
      digit_new: '10',
    });
    const topRow = borrow?.cells[1] ?? [];
    expect(topRow.filter((cell) => cell.struck).map((cell) => cell.value)).toEqual([
      '1',
      '0',
      '0',
      '0',
    ]);
    const borrowRow = (borrow?.cells[0] ?? []).map((cell) => cell.value).filter(Boolean);
    expect(borrowRow).toEqual(['0', '9', '9', '10']);
    const differences = steps
      .filter((step) => step.spoken_text_key === `${PREFIX}column`)
      .map((step) => step.spoken_params.difference);
    expect(differences).toEqual(['3', '1', '7']);
    expect(steps.at(-1)?.spoken_params.result).toBe('713');
  });

  it('borrows from the neighbor column', () => {
    const steps = planSubtraction('52', '17');
    const keys = keysOf(steps);
    expect(keys.indexOf('borrow')).toBe(keys.indexOf('column') - 1);
    const borrow = steps[keys.indexOf('borrow')];
    expect(borrow?.spoken_params).toEqual({
      from_digit: '5',
      from_new: '4',
      digit: '2',
      digit_new: '12',
    });
    expect(steps.at(-1)?.spoken_params.result).toBe('35');
  });

  it('subtracts decimals aligned by the comma', () => {
    const steps = planSubtraction('5', '2,75');
    const align = steps.find((step) => step.spoken_text_key === `${PREFIX}align_decimals`);
    expect(align?.spoken_params).toEqual({ places: '2' });
    expect(steps.at(-1)?.spoken_params.result).toBe('2,25');
  });

  it('rejects a negative result', () => {
    expect(() => planSubtraction('287', '1.000')).toThrow(ColumnArithmeticInputError);
    expect(() => planSubtraction('287', '1.000')).toThrow(
      expect.objectContaining({ code: 'negative_result' }),
    );
  });
});
