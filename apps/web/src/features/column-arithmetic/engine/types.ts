export type Operation = 'divide' | 'multiply' | 'add' | 'subtract';

export type CellKind = 'digit' | 'operator' | 'carry' | 'blank';

/** `comma_after` desenha a vírgula depois do algarismo sem ocupar coluna: unidade fica embaixo de unidade. */
export interface GridCell {
  value: string;
  kind: CellKind;
  underline?: boolean;
  remainder?: boolean;
  struck?: boolean;
  comma_after?: boolean;
}

export interface CellRef {
  row: number;
  col: number;
}

export interface ArithmeticStep {
  cells: GridCell[][];
  active: CellRef[];
  quotient?: string;
  divisor?: string;
  spoken_text_key: string;
  spoken_params: Record<string, string>;
}

export interface PlanOptions {
  max_decimal_places?: number;
}

export type InputProblemCode =
  'invalid_number' | 'too_many_digits' | 'division_by_zero' | 'negative_result' | 'invalid_option';

export class ColumnArithmeticInputError extends Error {
  constructor(readonly code: InputProblemCode) {
    super(code);
    this.name = 'ColumnArithmeticInputError';
  }
}

export const DEFAULT_MAX_DECIMAL_PLACES = 2;
export const MAX_OPERAND_DIGITS = 9;
export const MAX_DECIMAL_PLACES_LIMIT = 6;
export const COLUMN_ARITHMETIC_NAMESPACE = 'column-arithmetic';
