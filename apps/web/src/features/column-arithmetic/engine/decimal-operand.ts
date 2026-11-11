import { ColumnArithmeticInputError, MAX_OPERAND_DIGITS } from './types';

export interface DecimalOperand {
  integer_digits: string;
  fraction_digits: string;
}

const GROUPED_NUMBER = /^\d{1,3}(\.\d{3})+(,\d+)?$/;
const PLAIN_NUMBER = /^\d+(,\d+)?$/;

export function stripLeadingZeros(digits: string): string {
  const stripped = digits.replace(/^0+/, '');
  return stripped === '' ? '0' : stripped;
}

export function parseOperand(text: string): DecimalOperand {
  const trimmed = text.trim();
  if (!GROUPED_NUMBER.test(trimmed) && !PLAIN_NUMBER.test(trimmed)) {
    throw new ColumnArithmeticInputError('invalid_number');
  }
  const [integerPart = '', fractionPart = ''] = trimmed.replaceAll('.', '').split(',');
  const operand = { integer_digits: stripLeadingZeros(integerPart), fraction_digits: fractionPart };
  if (significantDigitCount(operand) > MAX_OPERAND_DIGITS) {
    throw new ColumnArithmeticInputError('too_many_digits');
  }
  return operand;
}

function significantDigitCount(operand: DecimalOperand): number {
  const integerCount = operand.integer_digits === '0' ? 0 : operand.integer_digits.length;
  return integerCount + operand.fraction_digits.length;
}

export function alignFractions(
  a: DecimalOperand,
  b: DecimalOperand,
): [DecimalOperand, DecimalOperand] {
  const places = Math.max(a.fraction_digits.length, b.fraction_digits.length);
  return [padFraction(a, places), padFraction(b, places)];
}

function padFraction(operand: DecimalOperand, places: number): DecimalOperand {
  return { ...operand, fraction_digits: operand.fraction_digits.padEnd(places, '0') };
}

/** Algarismos sem vírgula, com `places` casas: é o número que a conta usa depois de tirar as vírgulas. */
export function toScaledDigits(operand: DecimalOperand, places: number): string {
  return stripLeadingZeros(operand.integer_digits + padFraction(operand, places).fraction_digits);
}

export function isZero(operand: DecimalOperand): boolean {
  return /^0*$/.test(operand.integer_digits + operand.fraction_digits);
}

/** Compara pelo valor, sem ponto flutuante: alinha as casas e compara os algarismos. */
export function compareOperands(a: DecimalOperand, b: DecimalOperand): number {
  const [left, right] = alignFractions(a, b);
  const leftDigits = toScaledDigits(left, left.fraction_digits.length);
  const rightDigits = toScaledDigits(right, right.fraction_digits.length);
  if (leftDigits.length !== rightDigits.length) return leftDigits.length - rightDigits.length;
  if (leftDigits === rightDigits) return 0;
  return leftDigits < rightDigits ? -1 : 1;
}

export function formatPtBr(integer_digits: string, fraction_digits: string): string {
  const integerText = stripLeadingZeros(integer_digits).replace(/\B(?=(\d{3})+$)/g, '.');
  const fractionText = fraction_digits.replace(/0+$/, '');
  return fractionText === '' ? integerText : `${integerText},${fractionText}`;
}

/** Formata algarismos de uma conta sem vírgula, devolvendo as `places` últimas casas para depois da vírgula. */
export function formatScaled(digits: string, places: number): string {
  const padded = digits.padStart(places + 1, '0');
  return formatPtBr(padded.slice(0, padded.length - places), padded.slice(padded.length - places));
}

export function formatOperand(operand: DecimalOperand): string {
  return formatPtBr(operand.integer_digits, operand.fraction_digits);
}
