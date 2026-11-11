import { alignFractions, formatPtBr, parseOperand } from './decimal-operand';
import { ColumnArithmeticInputError, type InputProblemCode } from './types';

function expectProblem(text: string, code: InputProblemCode) {
  expect(() => parseOperand(text)).toThrow(ColumnArithmeticInputError);
  expect(() => parseOperand(text)).toThrow(expect.objectContaining({ code }));
}

describe('decimal operand', () => {
  it('parses pt-br numbers with thousands dots and decimal comma', () => {
    expect(parseOperand('1.036')).toEqual({ integer_digits: '1036', fraction_digits: '' });
    expect(parseOperand('2,5')).toEqual({ integer_digits: '2', fraction_digits: '5' });
    expect(parseOperand(' 0,25 ')).toEqual({ integer_digits: '0', fraction_digits: '25' });
    expect(parseOperand('007')).toEqual({ integer_digits: '7', fraction_digits: '' });
  });

  it('rejects malformed numbers', () => {
    for (const text of ['', '1,2,3', '1.23', '-5', '2,', ',5', 'abc', '1 000']) {
      expectProblem(text, 'invalid_number');
    }
  });

  it('rejects operands with more than 9 digits', () => {
    expectProblem('1234567890', 'too_many_digits');
    expectProblem('12345678,90', 'too_many_digits');
  });

  it('formats results in pt-br', () => {
    expect(formatPtBr('1323', '')).toBe('1.323');
    expect(formatPtBr('8', '75')).toBe('8,75');
    expect(formatPtBr('5', '0')).toBe('5');
    expect(formatPtBr('0', '33')).toBe('0,33');
  });

  it('aligns fraction digits with trailing zeros', () => {
    const [left, right] = alignFractions(parseOperand('1,5'), parseOperand('0,25'));
    expect(left.fraction_digits).toBe('50');
    expect(right.fraction_digits).toBe('25');
  });
});
