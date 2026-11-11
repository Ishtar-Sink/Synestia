import { cloneGrid, type Grid } from './grid-snapshot';
import type { ArithmeticStep, CellRef } from './types';

/** Cada passo guarda uma fotografia própria da grade, para o componente poder voltar ou pular passos. */
export class StepRecorder {
  grid: Grid;
  quotient?: string;
  divisor?: string;
  private readonly recorded: ArithmeticStep[] = [];

  constructor(grid: Grid) {
    this.grid = grid;
  }

  record(key: string, params: Record<string, string>, active: CellRef[]): void {
    const step: ArithmeticStep = {
      cells: cloneGrid(this.grid),
      active: active.map((ref) => ({ ...ref })),
      spoken_text_key: key,
      spoken_params: { ...params },
    };
    if (this.quotient !== undefined) step.quotient = this.quotient;
    if (this.divisor !== undefined) step.divisor = this.divisor;
    this.recorded.push(step);
  }

  steps(): ArithmeticStep[] {
    return [...this.recorded];
  }
}
