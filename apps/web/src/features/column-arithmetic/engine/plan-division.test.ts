import { planDivision } from './plan-division';
import type { ArithmeticStep } from './types';

const PREFIX = 'steps.divide.';

function keysOf(steps: ArithmeticStep[]): string[] {
  return steps.map((step) => step.spoken_text_key.replace(PREFIX, ''));
}

function stepsWithKey(steps: ArithmeticStep[], key: string): ArithmeticStep[] {
  return steps.filter((step) => step.spoken_text_key === PREFIX + key);
}

function lastOf(steps: ArithmeticStep[]): ArithmeticStep {
  const last = steps.at(-1);
  if (!last) throw new Error('no steps');
  return last;
}

describe('planSteps divide', () => {
  it('287 ÷ 11 follows the four questions and gives 26 remainder 1', () => {
    const steps = planDivision('287', '11', 0);
    expect(keysOf(steps)).toEqual([
      'setup',
      'too_small',
      'start_with',
      'how_many_times',
      'subtract',
      'bring_down',
      'how_many_times',
      'subtract',
      'result_with_remainder',
    ]);
    const partials = steps
      .filter((step) => ['too_small', 'start_with', 'bring_down'].includes(keysOf([step])[0] ?? ''))
      .map((step) => step.spoken_params.partial);
    expect(partials).toEqual(['2', '28', '67']);
    const guesses = stepsWithKey(steps, 'how_many_times').map((step) => step.spoken_params);
    expect(guesses.map((params) => params.times)).toEqual(['2', '6']);
    expect(guesses.map((params) => params.product)).toEqual(['22', '66']);
    expect(guesses[0]?.next_times).toBe('3');
    expect(guesses[0]?.next_product).toBe('33');
    const last = lastOf(steps);
    expect(last.quotient).toBe('26');
    expect(last.spoken_params.remainder).toBe('1');
    expect(steps.every((step) => step.divisor === '11')).toBe(true);
  });

  it('208 ÷ 2 writes the intermediate zero and gives 104', () => {
    const steps = planDivision('208', '2', 2);
    expect(keysOf(steps)).toEqual([
      'setup',
      'start_with',
      'how_many_times',
      'subtract',
      'bring_down',
      'zero_in_quotient',
      'bring_down',
      'how_many_times',
      'subtract',
      'result',
    ]);
    expect(stepsWithKey(steps, 'zero_in_quotient')[0]?.quotient).toBe('10');
    expect(lastOf(steps).quotient).toBe('104');
  });

  it('15 ÷ 2,5 equalizes the decimal places and solves 150 ÷ 25 = 6', () => {
    const steps = planDivision('15', '2,5', 2);
    expect(keysOf(steps)).toEqual([
      'setup',
      'equalize_decimals',
      'too_small',
      'too_small',
      'start_with',
      'how_many_times',
      'subtract',
      'result',
    ]);
    const equalize = stepsWithKey(steps, 'equalize_decimals')[0];
    expect(equalize?.spoken_params).toMatchObject({
      new_left: '150',
      new_right: '25',
      places: '1',
    });
    expect(steps[0]?.divisor).toBe('2,5');
    expect(steps.slice(1).every((step) => step.divisor === '25')).toBe(true);
    expect(lastOf(steps).quotient).toBe('6');
  });

  it('15 ÷ 2 places the comma and appends a zero to give 7,5', () => {
    const steps = planDivision('15', '2', 2);
    expect(keysOf(steps)).toEqual([
      'setup',
      'too_small',
      'start_with',
      'how_many_times',
      'subtract',
      'decimal_point',
      'how_many_times',
      'subtract',
      'result',
    ]);
    const decimalPoint = stepsWithKey(steps, 'decimal_point')[0];
    expect(decimalPoint?.spoken_params.partial).toBe('10');
    expect(decimalPoint?.quotient).toBe('7,');
    expect(lastOf(steps).quotient).toBe('7,5');
  });

  it('10 ÷ 3 stops at 2 decimal places with 3,33 and warns', () => {
    const steps = planDivision('10', '3', 2);
    const keys = keysOf(steps);
    const last = lastOf(steps);
    expect(last.spoken_text_key).toBe(`${PREFIX}repeating_stop`);
    expect(last.quotient).toBe('3,33');
    expect(last.spoken_params.places).toBe('2');
    expect(keys.lastIndexOf('append_zero')).toBeGreaterThan(-1);
    expect(keys.lastIndexOf('append_zero')).toBeLessThan(keys.lastIndexOf('how_many_times'));
  });

  it('max_decimal_places changes where a repeating decimal stops', () => {
    expect(lastOf(planDivision('10', '3', 3)).quotient).toBe('3,333');
    const elevenths = lastOf(planDivision('287', '11', 2));
    expect(elevenths.spoken_text_key).toBe(`${PREFIX}repeating_stop`);
    expect(elevenths.quotient).toBe('26,09');
  });

  it('each step is an independent snapshot of the grid', () => {
    const steps = planDivision('287', '11', 0);
    const firstCell = steps[0]?.cells[0]?.[1];
    if (!firstCell) throw new Error('missing cell');
    firstCell.value = '9';
    expect(steps[1]?.cells[0]?.[1]?.value).toBe('2');
  });

  it('marks the active digits of each step', () => {
    const steps = planDivision('287', '11', 0);
    expect(stepsWithKey(steps, 'too_small')[0]?.active).toEqual([{ row: 0, col: 1 }]);
    expect(stepsWithKey(steps, 'start_with')[0]?.active).toEqual([
      { row: 0, col: 1 },
      { row: 0, col: 2 },
    ]);
    const lastCells = lastOf(steps).cells.flat();
    expect(lastCells.filter((cell) => cell.remainder).map((cell) => cell.value)).toEqual(['1']);
  });
});
