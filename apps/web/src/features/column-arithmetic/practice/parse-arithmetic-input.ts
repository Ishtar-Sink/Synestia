import { validateOperands } from '../engine';
import type { InputProblemCode, Operation } from '../engine';

export type ParsedArithmetic =
  | { kind: 'ok'; operation: Operation; left: string; right: string }
  | { kind: 'error'; code: InputProblemCode | 'invalid_expression' };

const EXPRESSION = /^([\d.,]+)\s*([÷/:×xX*+−-])\s*([\d.,]+)$/;

const OPERATIONS: Record<string, Operation> = {
  '÷': 'divide',
  '/': 'divide',
  ':': 'divide',
  '×': 'multiply',
  x: 'multiply',
  X: 'multiply',
  '*': 'multiply',
  '+': 'add',
  '−': 'subtract',
  '-': 'subtract',
};

/** Lê a conta digitada: dois números no formato do motor (`1.036`, `2,5`) e um sinal (RF-36). */
export function parseArithmeticInput(text: string): ParsedArithmetic {
  const match = EXPRESSION.exec(text.trim());
  const operation = match?.[2] ? OPERATIONS[match[2]] : undefined;
  const left = match?.[1];
  const right = match?.[3];
  if (!operation || left === undefined || right === undefined) {
    return { kind: 'error', code: 'invalid_expression' };
  }
  const problem = validateOperands(operation, left, right);
  return problem ? { kind: 'error', code: problem.code } : { kind: 'ok', operation, left, right };
}
