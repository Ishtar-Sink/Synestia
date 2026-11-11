import { formatOperand, formatPtBr, parseOperand, toScaledDigits } from './decimal-operand';
import {
  appendDigit,
  createDividendGrid,
  createDivisionGrid,
  spanRefs,
  writeProductRow,
  writeRemainderRow,
} from './division-layout';
import { markCells } from './grid-snapshot';
import { StepRecorder } from './step-recorder';
import type { ArithmeticStep } from './types';

const KEY = 'steps.divide';

interface DivisionState {
  recorder: StepRecorder;
  divisor: bigint;
  digits: string;
  next_index: number;
  partial: bigint;
  row: number;
  start_col: number;
  end_col: number;
  decimals_written: number;
  comma_placed: boolean;
}

function partialRefs(state: DivisionState) {
  return spanRefs(state.row, state.end_col, state.end_col - state.start_col + 1);
}

function divisorText(state: DivisionState): string {
  return state.recorder.divisor ?? state.divisor.toString();
}

function writeQuotientDigit(state: DivisionState, digit: string): void {
  state.recorder.quotient = (state.recorder.quotient ?? '') + digit;
  if (state.comma_placed) state.decimals_written += 1;
}

function writeZeroInQuotient(state: DivisionState): void {
  writeQuotientDigit(state, '0');
  const params = { partial: state.partial.toString(), divisor: divisorText(state) };
  state.recorder.record(`${KEY}.zero_in_quotient`, params, partialRefs(state));
}

/** Pergunta 1, "cabe?": junta algarismos até o pedaço caber no divisor. */
function chooseFirstPartial(state: DivisionState): boolean {
  state.partial = BigInt(state.digits.slice(0, 1));
  state.next_index = 1;
  while (state.partial < state.divisor && state.next_index < state.digits.length) {
    const params = { partial: state.partial.toString(), divisor: divisorText(state) };
    state.recorder.record(`${KEY}.too_small`, params, partialRefs(state));
    state.partial = state.partial * 10n + BigInt(state.digits.charAt(state.next_index));
    state.next_index += 1;
    state.end_col += 1;
  }
  if (state.partial < state.divisor) {
    writeZeroInQuotient(state);
    return false;
  }
  const params = { partial: state.partial.toString(), divisor: divisorText(state) };
  state.recorder.record(`${KEY}.start_with`, params, partialRefs(state));
  return true;
}

/** Pergunta 2, "quantas vezes cabe sem passar?", seguida da subtração. */
function answerHowManyTimes(state: DivisionState): void {
  const { recorder, divisor, partial, end_col } = state;
  const times = partial / divisor;
  const product = (divisor * times).toString();
  writeQuotientDigit(state, times.toString());
  recorder.grid = writeProductRow(recorder.grid, product, end_col);
  recorder.record(
    `${KEY}.how_many_times`,
    {
      divisor: divisorText(state),
      partial: partial.toString(),
      times: times.toString(),
      product,
      next_times: (times + 1n).toString(),
      next_product: (divisor * (times + 1n)).toString(),
    },
    spanRefs(recorder.grid.length - 1, end_col, product.length),
  );
  const remainder = (partial - divisor * times).toString();
  recorder.grid = writeRemainderRow(recorder.grid, remainder, end_col);
  state.row = recorder.grid.length - 1;
  state.start_col = end_col - remainder.length + 1;
  state.partial = BigInt(remainder);
  const params = { partial: partial.toString(), product, remainder };
  recorder.record(`${KEY}.subtract`, params, partialRefs(state));
}

/** Pergunta 3, "quem desce agora?": devolve verdadeiro quando o pedaço volta a caber. */
function bringDownDigits(state: DivisionState): boolean {
  while (state.next_index < state.digits.length) {
    const digit = state.digits.charAt(state.next_index);
    state.next_index += 1;
    state.end_col += 1;
    state.recorder.grid = appendDigit(state.recorder.grid, state.row, state.end_col, digit);
    state.partial = state.partial * 10n + BigInt(digit);
    const params = { digit, partial: state.partial.toString() };
    state.recorder.record(`${KEY}.bring_down`, params, partialRefs(state));
    if (state.partial >= state.divisor) return true;
    writeZeroInQuotient(state);
  }
  return false;
}

/** Pergunta 4, "acabaram os números": vírgula no quociente e um zero a mais no resto. */
function extendWithZeros(state: DivisionState, maxDecimalPlaces: number): boolean {
  while (state.partial > 0n && state.decimals_written < maxDecimalPlaces) {
    const remainder = state.partial.toString();
    state.end_col += 1;
    state.recorder.grid = appendDigit(state.recorder.grid, state.row, state.end_col, '0');
    state.partial *= 10n;
    const partial = state.partial.toString();
    if (state.comma_placed) {
      state.recorder.record(`${KEY}.append_zero`, { partial }, partialRefs(state));
    } else {
      state.comma_placed = true;
      state.recorder.quotient = `${state.recorder.quotient ?? ''},`;
      state.recorder.record(`${KEY}.decimal_point`, { remainder, partial }, partialRefs(state));
    }
    if (state.partial >= state.divisor) return true;
    writeZeroInQuotient(state);
  }
  return false;
}

function finish(state: DivisionState, original: Record<string, string>, maxPlaces: number): void {
  const remainder = state.partial.toString();
  const { recorder } = state;
  const remainderRefs = spanRefs(state.row, state.end_col, remainder.length);
  recorder.grid = markCells(recorder.grid, remainderRefs, 'remainder');
  const [integerPart = '', fractionPart = ''] = (recorder.quotient ?? '').split(',');
  const quotient = formatPtBr(integerPart, fractionPart);
  if (state.partial === 0n) {
    recorder.record(`${KEY}.result`, { ...original, quotient }, remainderRefs);
  } else if (maxPlaces === 0) {
    const params = { ...original, quotient, remainder };
    recorder.record(`${KEY}.result_with_remainder`, params, remainderRefs);
  } else {
    const params = { ...original, quotient, places: String(maxPlaces) };
    recorder.record(`${KEY}.repeating_stop`, params, remainderRefs);
  }
}

export function planDivision(
  left: string,
  right: string,
  maxDecimalPlaces: number,
): ArithmeticStep[] {
  const dividend = parseOperand(left);
  const divisor = parseOperand(right);
  const original = { dividend: formatOperand(dividend), divisor: formatOperand(divisor) };
  const recorder = new StepRecorder(createDividendGrid(dividend, maxDecimalPlaces));
  recorder.divisor = original.divisor;
  recorder.quotient = '';
  recorder.record(`${KEY}.setup`, original, []);
  const places = Math.max(dividend.fraction_digits.length, divisor.fraction_digits.length);
  const newLeft = toScaledDigits(dividend, places);
  const newRight = toScaledDigits(divisor, places);
  if (places > 0) {
    recorder.grid = createDivisionGrid(newLeft, maxDecimalPlaces);
    recorder.divisor = newRight;
    const params = { ...original, places: String(places), new_left: newLeft, new_right: newRight };
    recorder.record(`${KEY}.equalize_decimals`, params, []);
  }
  const state: DivisionState = {
    recorder,
    divisor: BigInt(newRight),
    digits: newLeft,
    next_index: 0,
    partial: 0n,
    row: 0,
    start_col: 1,
    end_col: 1,
    decimals_written: 0,
    comma_placed: false,
  };
  let fits = chooseFirstPartial(state);
  for (;;) {
    if (fits) answerHowManyTimes(state);
    fits = bringDownDigits(state) || extendWithZeros(state, maxDecimalPlaces);
    if (!fits) break;
  }
  finish(state, original, maxDecimalPlaces);
  return recorder.steps();
}
