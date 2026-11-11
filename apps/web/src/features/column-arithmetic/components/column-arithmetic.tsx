import type { CSSProperties } from 'react';
import { useTranslation } from 'react-i18next';
import type { ArithmeticStep, CellRef, Operation } from '../engine';
import styles from './column-arithmetic.module.css';

interface ColumnArithmeticProps {
  step: ArithmeticStep;
  operation: Operation;
  left: string;
  right: string;
}

function isActive(active: CellRef[], row: number, col: number): boolean {
  return active.some((ref) => ref.row === row && ref.col === col);
}

/** Um passo da conta no formato do papel; o leitor de tela ouve a frase do passo (RF-35). */
export function ColumnArithmetic({ step, operation, left, right }: ColumnArithmeticProps) {
  const { t } = useTranslation('column-arithmetic');
  const columns = { '--ca-columns': step.cells[0]?.length ?? 1 } as CSSProperties;
  const label = t('walkthrough.figureLabel', { left, right, operator: t(`operator.${operation}`) });

  return (
    <figure className={styles.figure} aria-label={label}>
      <div className={styles.paper}>
        <div className={styles.grid} style={columns} aria-hidden="true" data-part="grid">
          {step.cells.flatMap((row, rowIndex) =>
            row.map((cell, colIndex) => (
              <span
                key={`${String(rowIndex)}-${String(colIndex)}`}
                className={styles.cell}
                data-kind={cell.kind}
                data-row={rowIndex}
                data-col={colIndex}
                data-active={isActive(step.active, rowIndex, colIndex) || undefined}
                data-underline={cell.underline || undefined}
                data-remainder={cell.remainder || undefined}
                data-struck={cell.struck || undefined}
                data-comma-after={cell.comma_after || undefined}
              >
                {cell.value}
              </span>
            )),
          )}
        </div>
        {operation === 'divide' && (
          <div className={styles.key} aria-hidden="true">
            <span className={styles.divisor} data-part="divisor">
              {step.divisor}
            </span>
            <span className={styles.quotient} data-part="quotient">
              {step.quotient}
            </span>
          </div>
        )}
      </div>
      <figcaption className={styles.visuallyHidden}>
        {t(step.spoken_text_key, step.spoken_params)}
      </figcaption>
    </figure>
  );
}
