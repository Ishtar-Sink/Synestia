import { addColumns, CARRY_ROW, readDigits } from './column-addition';
import {
  formatOperand,
  formatScaled,
  parseOperand,
  stripLeadingZeros,
  type DecimalOperand,
} from './decimal-operand';
import {
  clearRow,
  createGrid,
  markCells,
  rowRefs,
  setCell,
  writeRightAligned,
  type Grid,
} from './grid-snapshot';
import { StepRecorder } from './step-recorder';
import type { ArithmeticStep, CellRef } from './types';

const KEY = 'steps.multiply';
const TOP_ROW = 1;
const BOTTOM_ROW = 2;
const FIRST_PARTIAL_ROW = 3;

interface Factor {
  digits: string;
  places: number;
}

function toFactor(operand: DecimalOperand): Factor {
  return {
    digits: operand.integer_digits + operand.fraction_digits,
    places: operand.fraction_digits.length,
  };
}

/** Na multiplicação os números ficam alinhados à direita, unidade embaixo de unidade. */
function createFactorsGrid(top: Factor, bottom: Factor, withCommas: boolean): Grid {
  const partialRows = bottom.digits.length;
  const rows = FIRST_PARTIAL_ROW + partialRows + (partialRows > 1 ? 1 : 0);
  const lastCol = top.digits.length + bottom.digits.length;
  let grid = createGrid(rows, lastCol + 1);
  grid = writeRightAligned(grid, TOP_ROW, top.digits, lastCol);
  grid = writeRightAligned(grid, BOTTOM_ROW, bottom.digits, lastCol);
  grid = setCell(grid, { row: BOTTOM_ROW, col: 0 }, { value: '×', kind: 'operator' });
  grid = markCells(grid, rowRefs(grid, BOTTOM_ROW), 'underline');
  if (!withCommas) return grid;
  const commaRefs: CellRef[] = [];
  if (top.places > 0) commaRefs.push({ row: TOP_ROW, col: lastCol - top.places });
  if (bottom.places > 0) commaRefs.push({ row: BOTTOM_ROW, col: lastCol - bottom.places });
  return markCells(grid, commaRefs, 'comma_after');
}

function shiftRow(recorder: StepRecorder, row: number, places: number, lastCol: number): void {
  recorder.grid = clearRow(recorder.grid, CARRY_ROW);
  recorder.grid = writeRightAligned(recorder.grid, row, '0'.repeat(places), lastCol);
  const refs = rowRefs(recorder.grid, row, lastCol - places + 1, lastCol);
  recorder.record(`${KEY}.shift_row`, { places: String(places) }, refs);
}

/** Um produto parcial: o algarismo de baixo vezes cada algarismo de cima, com o "vai um". */
function writePartialRow(recorder: StepRecorder, top: Factor, bottomDigit: string, shift: number) {
  const row = FIRST_PARTIAL_ROW + shift;
  const lastCol = (recorder.grid[0]?.length ?? 0) - 1;
  if (shift > 0) shiftRow(recorder, row, shift, lastCol);
  let carry = 0;
  for (let index = 0; index < top.digits.length; index += 1) {
    const topDigit = top.digits.charAt(top.digits.length - 1 - index);
    const col = lastCol - shift - index;
    const product = Number(bottomDigit) * Number(topDigit) + carry;
    const isLastDigit = index === top.digits.length - 1;
    const written = isLastDigit ? String(product) : String(product % 10);
    const carryOut = isLastDigit ? 0 : Math.floor(product / 10);
    recorder.grid = writeRightAligned(recorder.grid, row, written, col);
    if (carryOut > 0) {
      const carryCell = { value: String(carryOut), kind: 'carry' as const };
      recorder.grid = setCell(recorder.grid, { row: CARRY_ROW, col: col - 1 }, carryCell);
    }
    const params = {
      bottom_digit: bottomDigit,
      top_digit: topDigit,
      carry_in: String(carry),
      product: String(product),
      written,
      carry_out: String(carryOut),
    };
    const refs = [
      { row: TOP_ROW, col },
      { row: BOTTOM_ROW, col: lastCol - shift },
      ...rowRefs(recorder.grid, row, col - written.length + 1, col),
    ];
    recorder.record(`${KEY}.digit_product`, params, refs);
    carry = carryOut;
  }
}

function sumPartialRows(recorder: StepRecorder, partialRows: number): string {
  if (partialRows === 1) return readDigits(recorder.grid, FIRST_PARTIAL_ROW);
  const lastPartialRow = FIRST_PARTIAL_ROW + partialRows - 1;
  recorder.grid = clearRow(recorder.grid, CARRY_ROW);
  recorder.grid = setCell(
    recorder.grid,
    { row: lastPartialRow, col: 0 },
    {
      value: '+',
      kind: 'operator',
    },
  );
  recorder.grid = markCells(recorder.grid, rowRefs(recorder.grid, lastPartialRow), 'underline');
  recorder.record(`${KEY}.add_partials`, {}, []);
  const rows = Array.from({ length: partialRows }, (_, index) => FIRST_PARTIAL_ROW + index);
  return addColumns(recorder, rows, lastPartialRow + 1, CARRY_ROW, KEY);
}

export function planMultiplication(left: string, right: string): ArithmeticStep[] {
  const topOperand = parseOperand(left);
  const bottomOperand = parseOperand(right);
  const operands = { left: formatOperand(topOperand), right: formatOperand(bottomOperand) };
  const top = toFactor(topOperand);
  const bottom = toFactor(bottomOperand);
  const hasCommas = top.places + bottom.places > 0;
  const recorder = new StepRecorder(createFactorsGrid(top, bottom, true));
  recorder.record(`${KEY}.setup`, operands, []);
  if (hasCommas) {
    recorder.grid = createFactorsGrid(top, bottom, false);
    const params = {
      left_digits: stripLeadingZeros(top.digits),
      right_digits: stripLeadingZeros(bottom.digits),
    };
    recorder.record(`${KEY}.ignore_commas`, params, []);
  }
  for (let shift = 0; shift < bottom.digits.length; shift += 1) {
    const bottomDigit = bottom.digits.charAt(bottom.digits.length - 1 - shift);
    writePartialRow(recorder, top, bottomDigit, shift);
  }
  const digits = sumPartialRows(recorder, bottom.digits.length);
  const totalPlaces = top.places + bottom.places;
  const result = formatScaled(digits, totalPlaces);
  if (hasCommas) placeComma(recorder, top, bottom, result);
  recorder.record(`${KEY}.result`, { ...operands, result }, []);
  return recorder.steps();
}

function placeComma(recorder: StepRecorder, top: Factor, bottom: Factor, result: string): void {
  const resultRow = recorder.grid.length - 1;
  const lastCol = (recorder.grid[0]?.length ?? 0) - 1;
  const ref = { row: resultRow, col: lastCol - top.places - bottom.places };
  recorder.grid = markCells(recorder.grid, [ref], 'comma_after');
  const params = {
    left_places: String(top.places),
    right_places: String(bottom.places),
    total_places: String(top.places + bottom.places),
    result,
  };
  recorder.record(`${KEY}.place_comma`, params, [ref]);
}
