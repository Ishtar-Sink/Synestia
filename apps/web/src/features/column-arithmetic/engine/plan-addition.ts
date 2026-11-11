import {
  addColumns,
  BOTTOM_ROW,
  CARRY_ROW,
  createStackedGrid,
  RESULT_ROW,
  TOP_ROW,
} from './column-addition';
import { alignFractions, formatOperand, formatScaled, parseOperand } from './decimal-operand';
import { StepRecorder } from './step-recorder';
import type { ArithmeticStep } from './types';

const KEY = 'steps.add';

export function planAddition(left: string, right: string): ArithmeticStep[] {
  const top = parseOperand(left);
  const bottom = parseOperand(right);
  const operands = { left: formatOperand(top), right: formatOperand(bottom) };
  const layout = createStackedGrid(top, bottom, '+');
  const recorder = new StepRecorder(layout.grid);
  recorder.record(`${KEY}.setup`, operands, []);
  if (top.fraction_digits.length !== bottom.fraction_digits.length) {
    recorder.grid = createStackedGrid(...alignFractions(top, bottom), '+').grid;
    recorder.record(`${KEY}.align_decimals`, { places: String(layout.fraction_places) }, []);
  }
  const commaCol = layout.fraction_places > 0 ? layout.units_col : undefined;
  const rows = [TOP_ROW, BOTTOM_ROW];
  const digits = addColumns(recorder, rows, RESULT_ROW, CARRY_ROW, KEY, commaCol);
  const result = formatScaled(digits, layout.fraction_places);
  recorder.record(`${KEY}.result`, { ...operands, result }, []);
  return recorder.steps();
}
