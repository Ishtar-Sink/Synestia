import type { DecimalOperand } from './decimal-operand';
import {
  createGrid,
  digitCell,
  getCell,
  markCells,
  rowRefs,
  setCell,
  writeRightAligned,
  type Grid,
} from './grid-snapshot';
import type { StepRecorder } from './step-recorder';
import type { CellRef } from './types';

export const CARRY_ROW = 0;
export const TOP_ROW = 1;
export const BOTTOM_ROW = 2;
export const RESULT_ROW = 3;

export interface StackedLayout {
  grid: Grid;
  units_col: number;
  fraction_places: number;
}

function writeOperand(grid: Grid, row: number, operand: DecimalOperand, unitsCol: number): Grid {
  const digits = operand.integer_digits + operand.fraction_digits;
  const next = writeRightAligned(grid, row, digits, unitsCol + operand.fraction_digits.length);
  if (operand.fraction_digits === '') return next;
  return markCells(next, [{ row, col: unitsCol }], 'comma_after');
}

/**
 * Grade da soma e da subtração, alinhada pela vírgula: linha 0 dos "vai um" ou empréstimos,
 * uma coluna livre para o último "vai um" e o operador na coluna 0.
 */
export function createStackedGrid(
  top: DecimalOperand,
  bottom: DecimalOperand,
  operator: string,
): StackedLayout {
  const integerPlaces = Math.max(top.integer_digits.length, bottom.integer_digits.length);
  const fractionPlaces = Math.max(top.fraction_digits.length, bottom.fraction_digits.length);
  const unitsCol = 1 + integerPlaces;
  let grid = createGrid(4, unitsCol + 1 + fractionPlaces);
  grid = writeOperand(grid, TOP_ROW, top, unitsCol);
  grid = writeOperand(grid, BOTTOM_ROW, bottom, unitsCol);
  grid = setCell(grid, { row: BOTTOM_ROW, col: 0 }, { value: operator, kind: 'operator' });
  grid = markCells(grid, rowRefs(grid, BOTTOM_ROW), 'underline');
  return { grid, units_col: unitsCol, fraction_places: fractionPlaces };
}

export function digitAt(grid: Grid, ref: CellRef): number | undefined {
  const cell = getCell(grid, ref);
  return cell.kind === 'digit' && cell.value !== '' ? Number(cell.value) : undefined;
}

export function leftmostDigitCol(grid: Grid, rows: number[]): number {
  const cols = grid[0]?.length ?? 0;
  for (let col = 0; col < cols; col += 1) {
    if (rows.some((row) => digitAt(grid, { row, col }) !== undefined)) return col;
  }
  return cols;
}

export function readDigits(grid: Grid, row: number): string {
  return (grid[row] ?? [])
    .filter((cell) => cell.kind === 'digit')
    .map((cell) => cell.value)
    .join('');
}

/** Escreve o algarismo sem apagar a vírgula já descida para a célula. */
export function writeKeepingMarks(grid: Grid, ref: CellRef, value: string): Grid {
  return setCell(grid, ref, { ...getCell(grid, ref), value, kind: 'digit' });
}

export function recordComma(recorder: StepRecorder, keyPrefix: string, ref: CellRef): void {
  recorder.grid = markCells(recorder.grid, [ref], 'comma_after');
  recorder.record(`${keyPrefix}.comma`, {}, [ref]);
}

function columnParams(digits: number[], carryIn: number, sum: number): Record<string, string> {
  const shared = { carry_in: String(carryIn), sum: String(sum), written: String(sum % 10) };
  const carryOut = String(Math.floor(sum / 10));
  if (digits.length === 1) return { digit: String(digits[0]), ...shared, carry_out: carryOut };
  const bottom = digits.at(-1) ?? 0;
  const top = sum - carryIn - bottom;
  return { top_digit: String(top), bottom_digit: String(bottom), ...shared, carry_out: carryOut };
}

/** Soma coluna a coluna, da direita para a esquerda, como no papel; devolve os algarismos do resultado. */
export function addColumns(
  recorder: StepRecorder,
  rows: number[],
  resultRow: number,
  carryRow: number,
  keyPrefix: string,
  commaCol?: number,
): string {
  const cols = recorder.grid[0]?.length ?? 0;
  const leftmost = leftmostDigitCol(recorder.grid, rows);
  let carry = 0;
  for (let col = cols - 1; col >= leftmost; col -= 1) {
    if (col === commaCol) recordComma(recorder, keyPrefix, { row: resultRow, col });
    const refs = rows.map((row) => ({ row, col }));
    const digits = refs.flatMap((ref) => digitAt(recorder.grid, ref) ?? []);
    if (digits.length === 0) continue;
    const sum = digits.reduce((total, digit) => total + digit, carry);
    const resultRef = { row: resultRow, col };
    recorder.grid = writeKeepingMarks(recorder.grid, resultRef, String(sum % 10));
    const carryOut = Math.floor(sum / 10);
    if (carryOut > 0 && col > leftmost) {
      const carryCell = { value: String(carryOut), kind: 'carry' as const };
      recorder.grid = setCell(recorder.grid, { row: carryRow, col: col - 1 }, carryCell);
    }
    const key = digits.length === 1 ? 'column_single' : 'column';
    recorder.record(`${keyPrefix}.${key}`, columnParams(digits, carry, sum), [...refs, resultRef]);
    carry = carryOut;
  }
  if (carry > 0) {
    const ref = { row: resultRow, col: leftmost - 1 };
    recorder.grid = setCell(recorder.grid, ref, digitCell(String(carry)));
    recorder.record(`${keyPrefix}.final_carry`, { carry: String(carry) }, [ref]);
  }
  return readDigits(recorder.grid, resultRow);
}
