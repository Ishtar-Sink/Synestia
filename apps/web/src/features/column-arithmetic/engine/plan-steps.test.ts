import i18next from 'i18next';
import ICU from 'i18next-icu';
import messages from '../../../i18n/pt-br/column-arithmetic.json';
import { planSteps, validateOperands } from './plan-steps';
import {
  COLUMN_ARITHMETIC_NAMESPACE,
  ColumnArithmeticInputError,
  type InputProblemCode,
  type Operation,
  type PlanOptions,
} from './types';

const ALL_PROBLEM_CODES: InputProblemCode[] = [
  'invalid_number',
  'too_many_digits',
  'division_by_zero',
  'negative_result',
  'invalid_option',
];

const SAMPLE_PROBLEMS: [Operation, string, string, PlanOptions?][] = [
  ['divide', '287', '11', { max_decimal_places: 0 }],
  ['divide', '208', '2'],
  ['divide', '15', '2,5'],
  ['divide', '15', '2'],
  ['divide', '10', '3'],
  ['multiply', '3,5', '2,5'],
  ['multiply', '47', '36'],
  ['add', '1.036', '287'],
  ['add', '2,5', '1,25'],
  ['add', '95', '7'],
  ['subtract', '1.000', '287'],
  ['subtract', '52', '17'],
  ['subtract', '5', '2,75'],
];

function expectProblem(run: () => unknown, code: InputProblemCode) {
  expect(run).toThrow(ColumnArithmeticInputError);
  expect(run).toThrow(expect.objectContaining({ code }));
}

describe('planSteps', () => {
  it('dispatches each operation to its planner', () => {
    expect(planSteps('divide', '15', '2')[0]?.spoken_text_key).toBe('steps.divide.setup');
    expect(planSteps('multiply', '3,5', '2,5')[0]?.spoken_text_key).toBe('steps.multiply.setup');
    expect(planSteps('add', '1.036', '287')[0]?.spoken_text_key).toBe('steps.add.setup');
    expect(planSteps('subtract', '1.000', '287')[0]?.spoken_text_key).toBe('steps.subtract.setup');
  });

  it('uses 2 decimal places by default', () => {
    expect(planSteps('divide', '10', '3').at(-1)?.quotient).toBe('3,33');
  });

  it('rejects division by zero with division_by_zero', () => {
    expectProblem(() => planSteps('divide', '5', '0'), 'division_by_zero');
    expectProblem(() => planSteps('divide', '5', '0,0'), 'division_by_zero');
    expect(validateOperands('divide', '5', '0')).toEqual({ code: 'division_by_zero' });
  });

  it('rejects invalid max_decimal_places', () => {
    for (const places of [-1, 1.5, 7]) {
      expectProblem(
        () => planSteps('divide', '10', '3', { max_decimal_places: places }),
        'invalid_option',
      );
    }
  });

  it('validateOperands returns null for valid input', () => {
    expect(validateOperands('divide', '15', '2,5')).toBeNull();
  });

  it('every spoken_text_key renders in pt-br without missing params', async () => {
    const ns = COLUMN_ARITHMETIC_NAMESPACE;
    const i18n = i18next.createInstance();
    // O i18next só acha os recursos pela tag canônica, a mesma do createI18n do app.
    await i18n.use(ICU).init({
      lng: 'pt-BR',
      ns: [ns],
      defaultNS: ns,
      resources: { 'pt-BR': { [ns]: messages } },
      interpolation: { escapeValue: false },
    });
    for (const [operation, left, right, options] of SAMPLE_PROBLEMS) {
      for (const step of planSteps(operation, left, right, options)) {
        expect(i18n.exists(step.spoken_text_key, { ns })).toBe(true);
        const text = i18n.t(step.spoken_text_key, { ns, ...step.spoken_params });
        expect(text).not.toContain('{');
        expect(text).not.toContain(step.spoken_text_key);
      }
    }
    for (const code of ALL_PROBLEM_CODES) {
      expect(i18n.exists(`errors.${code}`, { ns })).toBe(true);
    }
  });
});
