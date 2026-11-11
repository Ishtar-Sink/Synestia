import type { CellRef, GridCell } from './types';

export type Grid = GridCell[][];

export type CellMark = 'underline' | 'remainder' | 'struck' | 'comma_after';

const BLANK_CELL: GridCell = { value: '', kind: 'blank' };

export function createGrid(rows: number, cols: number): Grid {
  return Array.from({ length: rows }, () =>
    Array.from({ length: cols }, () => ({ ...BLANK_CELL })),
  );
}

export function addRow(grid: Grid): Grid {
  const cols = grid[0]?.length ?? 0;
  return [...cloneGrid(grid), Array.from({ length: cols }, () => ({ ...BLANK_CELL }))];
}

export function cloneGrid(grid: Grid): Grid {
  return grid.map((row) => row.map((cell) => ({ ...cell })));
}

export function getCell(grid: Grid, ref: CellRef): GridCell {
  return grid[ref.row]?.[ref.col] ?? { ...BLANK_CELL };
}

export function setCell(grid: Grid, ref: CellRef, cell: GridCell): Grid {
  const next = cloneGrid(grid);
  const row = next[ref.row];
  if (row && ref.col >= 0 && ref.col < row.length) row[ref.col] = { ...cell };
  return next;
}

export function markCells(grid: Grid, refs: CellRef[], mark: CellMark): Grid {
  const next = cloneGrid(grid);
  for (const ref of refs) {
    const cell = next[ref.row]?.[ref.col];
    if (cell) cell[mark] = true;
  }
  return next;
}

/** Linha inteira como referências, para marcar ou destacar de uma vez. */
export function rowRefs(grid: Grid, row: number, fromCol = 0, toCol?: number): CellRef[] {
  const lastCol = toCol ?? (grid[row]?.length ?? 0) - 1;
  return Array.from({ length: Math.max(lastCol - fromCol + 1, 0) }, (_, index) => ({
    row,
    col: fromCol + index,
  }));
}

export function clearRow(grid: Grid, row: number): Grid {
  return grid.map((cells, index) =>
    index === row ? cells.map(() => ({ ...BLANK_CELL })) : cells.map((cell) => ({ ...cell })),
  );
}

export function digitCell(value: string): GridCell {
  return { value, kind: 'digit' };
}

/** Escreve os algarismos terminando em `endCol`, como unidade embaixo de unidade. */
export function writeRightAligned(grid: Grid, row: number, digits: string, endCol: number): Grid {
  let next = grid;
  for (let index = 0; index < digits.length; index += 1) {
    const col = endCol - digits.length + 1 + index;
    next = setCell(next, { row, col }, digitCell(digits.charAt(index)));
  }
  return next;
}
