import {
  addRow,
  createGrid,
  digitCell,
  markCells,
  setCell,
  writeRightAligned,
  type Grid,
} from './grid-snapshot';
import type { DecimalOperand } from './decimal-operand';
import type { CellRef } from './types';

export const DIVISION_SIGN = '−';

/** Coluna 0 guarda o sinal; as colunas vazias à direita recebem os zeros acrescentados depois da vírgula. */
export function createDivisionGrid(dividendDigits: string, maxDecimalPlaces: number): Grid {
  const grid = createGrid(1, 1 + dividendDigits.length + maxDecimalPlaces);
  return writeRightAligned(grid, 0, dividendDigits, dividendDigits.length);
}

/** Grade do dividendo como digitado, com a vírgula, antes de igualar as casas. */
export function createDividendGrid(dividend: DecimalOperand, maxDecimalPlaces: number): Grid {
  const digits = dividend.integer_digits + dividend.fraction_digits;
  const grid = createDivisionGrid(digits, maxDecimalPlaces);
  if (dividend.fraction_digits === '') return grid;
  return markCells(grid, [{ row: 0, col: dividend.integer_digits.length }], 'comma_after');
}

export function spanRefs(row: number, endCol: number, length: number): CellRef[] {
  return Array.from({ length }, (_, index) => ({ row, col: endCol - length + 1 + index }));
}

export function writeProductRow(grid: Grid, product: string, endCol: number): Grid {
  const row = grid.length;
  let next = writeRightAligned(addRow(grid), row, product, endCol);
  next = setCell(
    next,
    { row, col: endCol - product.length },
    { value: DIVISION_SIGN, kind: 'operator' },
  );
  return markCells(next, spanRefs(row, endCol, product.length), 'underline');
}

export function writeRemainderRow(grid: Grid, remainder: string, endCol: number): Grid {
  return writeRightAligned(addRow(grid), grid.length, remainder, endCol);
}

export function appendDigit(grid: Grid, row: number, col: number, digit: string): Grid {
  return setCell(grid, { row, col }, digitCell(digit));
}
