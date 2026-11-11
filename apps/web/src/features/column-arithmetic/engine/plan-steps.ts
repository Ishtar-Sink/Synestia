import { compareOperands, isZero, parseOperand, type DecimalOperand } from './decimal-operand';
import { planAddition } from './plan-addition';
import { planDivision } from './plan-division';
import { planMultiplication } from './plan-multiplication';
import { planSubtraction } from './plan-subtraction';
import {
  ColumnArithmeticInputError,
  DEFAULT_MAX_DECIMAL_PLACES,
  MAX_DECIMAL_PLACES_LIMIT,
  type ArithmeticStep,
  type InputProblemCode,
  type Operation,
  type PlanOptions,
} from './types';

type InputProblem = { code: InputProblemCode } | null;

function parseBoth(left: string, right: string): [DecimalOperand, DecimalOperand] | InputProblem {
  try {
    return [parseOperand(left), parseOperand(right)];
  } catch (error) {
    if (error instanceof ColumnArithmeticInputError) return { code: error.code };
    throw error;
  }
}

function isValidDecimalPlaces(places: number | undefined): boolean {
  if (places === undefined) return true;
  return Number.isInteger(places) && places >= 0 && places <= MAX_DECIMAL_PLACES_LIMIT;
}

/** Valida sem lançar, para a tela explicar o problema antes de abrir os passos. */
export function validateOperands(
  operation: Operation,
  left: string,
  right: string,
  options?: PlanOptions,
): InputProblem {
  const parsed = parseBoth(left, right);
  if (!Array.isArray(parsed)) return parsed;
  if (!isValidDecimalPlaces(options?.max_decimal_places)) return { code: 'invalid_option' };
  const [top, bottom] = parsed;
  if (operation === 'divide' && isZero(bottom)) return { code: 'division_by_zero' };
  if (operation === 'subtract' && compareOperands(top, bottom) < 0) {
    return { code: 'negative_result' };
  }
  return null;
}

export function planSteps(
  operation: Operation,
  left: string,
  right: string,
  options?: PlanOptions,
): ArithmeticStep[] {
  const problem = validateOperands(operation, left, right, options);
  if (problem) throw new ColumnArithmeticInputError(problem.code);
  switch (operation) {
    case 'divide':
      return planDivision(left, right, options?.max_decimal_places ?? DEFAULT_MAX_DECIMAL_PLACES);
    case 'multiply':
      return planMultiplication(left, right);
    case 'add':
      return planAddition(left, right);
    case 'subtract':
      return planSubtraction(left, right);
  }
}
