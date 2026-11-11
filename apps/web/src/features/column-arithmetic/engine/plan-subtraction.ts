import {
  BOTTOM_ROW,
  CARRY_ROW,
  createStackedGrid,
  digitAt,
  leftmostDigitCol,
  readDigits,
  recordComma,
  RESULT_ROW,
  TOP_ROW,
  writeKeepingMarks,
} from './column-addition';
import {
  alignFractions,
  compareOperands,
  formatOperand,
  formatScaled,
  parseOperand,
} from './decimal-operand';
import { markCells, rowRefs, setCell } from './grid-snapshot';
import { StepRecorder } from './step-recorder';
import { ColumnArithmeticInputError, type ArithmeticStep } from './types';

const KEY = 'steps.subtract';

/** Valor atual de cada algarismo de cima, já com os empréstimos; a grade só mostra a troca. */
type TopValues = number[];

function rewriteTop(recorder: StepRecorder, values: TopValues, fromCol: number, toCol: number) {
  const refs = rowRefs(recorder.grid, TOP_ROW, fromCol, toCol);
  recorder.grid = markCells(recorder.grid, refs, 'struck');
  for (const { col } of refs) {
    const cell = { value: String(values[col] ?? 0), kind: 'carry' as const };
    recorder.grid = setCell(recorder.grid, { row: CARRY_ROW, col }, cell);
  }
  return refs;
}

function borrowFor(recorder: StepRecorder, values: TopValues, col: number): void {
  const digit = values[col] ?? 0;
  let lender = col - 1;
  while ((values[lender] ?? 0) === 0 && lender > 0) lender -= 1;
  const fromDigit = values[lender] ?? 0;
  values[lender] = fromDigit - 1;
  for (let zero = lender + 1; zero < col; zero += 1) values[zero] = 9;
  values[col] = digit + 10;
  const refs = rewriteTop(recorder, values, lender, col);
  const shared = { from_digit: String(fromDigit), from_new: String(fromDigit - 1) };
  if (lender === col - 1) {
    const params = { ...shared, digit: String(digit), digit_new: String(digit + 10) };
    recorder.record(`${KEY}.borrow`, params, refs);
    return;
  }
  const params = { ...shared, zeros: String(col - 1 - lender), digit_new: String(digit + 10) };
  recorder.record(`${KEY}.borrow_across_zeros`, params, refs);
}

function subtractColumn(recorder: StepRecorder, values: TopValues, col: number, leftmost: number) {
  const bottomDigit = digitAt(recorder.grid, { row: BOTTOM_ROW, col });
  if (bottomDigit !== undefined && (values[col] ?? 0) < bottomDigit) {
    borrowFor(recorder, values, col);
  }
  const topValue = values[col] ?? 0;
  const resultRef = { row: RESULT_ROW, col };
  const refs = [{ row: TOP_ROW, col }, { row: BOTTOM_ROW, col }, resultRef];
  if (bottomDigit === undefined && col === leftmost && topValue === 0) {
    recorder.record(`${KEY}.leading_zero`, {}, refs);
    return;
  }
  const difference = topValue - (bottomDigit ?? 0);
  recorder.grid = writeKeepingMarks(recorder.grid, resultRef, String(difference));
  if (bottomDigit === undefined) {
    recorder.record(`${KEY}.column_single`, { digit: String(topValue) }, refs);
    return;
  }
  const params = {
    top_digit: String(topValue),
    bottom_digit: String(bottomDigit),
    difference: String(difference),
  };
  recorder.record(`${KEY}.column`, params, refs);
}

export function planSubtraction(left: string, right: string): ArithmeticStep[] {
  const top = parseOperand(left);
  const bottom = parseOperand(right);
  if (compareOperands(top, bottom) < 0) throw new ColumnArithmeticInputError('negative_result');
  const operands = { left: formatOperand(top), right: formatOperand(bottom) };
  const layout = createStackedGrid(top, bottom, '−');
  const recorder = new StepRecorder(layout.grid);
  recorder.record(`${KEY}.setup`, operands, []);
  if (top.fraction_digits.length !== bottom.fraction_digits.length) {
    recorder.grid = createStackedGrid(...alignFractions(top, bottom), '−').grid;
    recorder.record(`${KEY}.align_decimals`, { places: String(layout.fraction_places) }, []);
  }
  const values: TopValues = (recorder.grid[TOP_ROW] ?? []).map((_, col) => {
    return digitAt(recorder.grid, { row: TOP_ROW, col }) ?? 0;
  });
  const leftmost = leftmostDigitCol(recorder.grid, [TOP_ROW]);
  for (let col = values.length - 1; col >= leftmost; col -= 1) {
    if (layout.fraction_places > 0 && col === layout.units_col) {
      recordComma(recorder, KEY, { row: RESULT_ROW, col });
    }
    subtractColumn(recorder, values, col, leftmost);
  }
  const digits = readDigits(recorder.grid, RESULT_ROW);
  const result = formatScaled(digits, layout.fraction_places);
  recorder.record(`${KEY}.result`, { ...operands, result }, []);
  return recorder.steps();
}
