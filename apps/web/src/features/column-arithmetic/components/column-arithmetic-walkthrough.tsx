import { Button } from '@ishtar-sink/vega';
import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { planSteps } from '../engine';
import type { Operation } from '../engine';
import { ColumnArithmetic } from './column-arithmetic';
import styles from './column-arithmetic.module.css';
import { MultiplicationTable } from './multiplication-table';

interface WalkthroughProps {
  operation: Operation;
  left: string;
  right: string;
}

/** Percorre os passos do motor, um por vez, anunciando cada um ao leitor de tela (RF-35, CT-21). */
export function ColumnArithmeticWalkthrough({ operation, left, right }: WalkthroughProps) {
  const { t } = useTranslation('column-arithmetic');
  const steps = useMemo(() => planSteps(operation, left, right), [operation, left, right]);
  const expression = `${operation} ${left} ${right}`;
  const [position, setPosition] = useState({ expression, index: 0 });
  // Uma conta nova volta ao primeiro passo.
  const index = position.expression === expression ? position.index : 0;
  const step = steps[index];
  if (!step) return null;
  const goTo = (target: number) => {
    setPosition({ expression, index: target });
  };

  return (
    <section className={styles.stack}>
      <ColumnArithmetic step={step} operation={operation} left={left} right={right} />
      <p className={styles.position}>
        {t('walkthrough.position', { current: index + 1, total: steps.length })}
      </p>
      <p role="status" aria-live="polite" className={styles.spoken}>
        {t(step.spoken_text_key, step.spoken_params)}
      </p>
      <div className={styles.actions}>
        <Button
          variant="secondary"
          size="lg"
          disabled={index === 0}
          onClick={() => {
            goTo(index - 1);
          }}
        >
          {t('walkthrough.previous')}
        </Button>
        <Button
          variant="primary"
          size="lg"
          disabled={index === steps.length - 1}
          onClick={() => {
            goTo(index + 1);
          }}
        >
          {t('walkthrough.next')}
        </Button>
      </div>
      {operation === 'divide' && <MultiplicationTable factor={steps.at(-1)?.divisor ?? right} />}
    </section>
  );
}
