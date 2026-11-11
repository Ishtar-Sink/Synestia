import { parseArithmeticInput } from './parse-arithmetic-input';

describe('parseArithmeticInput', () => {
  it('parses a division with a decimal divisor', () => {
    expect(parseArithmeticInput('15 ÷ 2,5')).toEqual({
      kind: 'ok',
      operation: 'divide',
      left: '15',
      right: '2,5',
    });
  });

  it('accepts the alternative operator symbols', () => {
    expect(parseArithmeticInput('15 / 2,5')).toMatchObject({ operation: 'divide' });
    expect(parseArithmeticInput('15 : 2,5')).toMatchObject({ operation: 'divide' });
    for (const text of ['3,5 x 2,5', '3,5 * 2,5', '3,5 × 2,5']) {
      expect(parseArithmeticInput(text)).toMatchObject({ operation: 'multiply' });
    }
    expect(parseArithmeticInput('1.036 + 287')).toEqual({
      kind: 'ok',
      operation: 'add',
      left: '1.036',
      right: '287',
    });
    expect(parseArithmeticInput('1.000 - 287')).toMatchObject({ operation: 'subtract' });
    expect(parseArithmeticInput('1.000 − 287')).toMatchObject({ operation: 'subtract' });
  });

  it('rejects division by zero', () => {
    expect(parseArithmeticInput('5 ÷ 0')).toEqual({ kind: 'error', code: 'division_by_zero' });
    expect(parseArithmeticInput('5 ÷ 0,0')).toEqual({ kind: 'error', code: 'division_by_zero' });
  });

  it('passes on the engine input problems', () => {
    expect(parseArithmeticInput('2,5,1 + 1')).toEqual({ kind: 'error', code: 'invalid_number' });
    expect(parseArithmeticInput('287 − 1.000')).toEqual({ kind: 'error', code: 'negative_result' });
  });

  it('rejects an expression it cannot read', () => {
    for (const text of ['', 'abc', '5 ÷', '5 ÷ 2 ÷ 3']) {
      expect(parseArithmeticInput(text)).toEqual({ kind: 'error', code: 'invalid_expression' });
    }
  });
});
