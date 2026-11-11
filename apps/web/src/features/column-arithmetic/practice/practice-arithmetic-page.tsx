import { Button, Callout, EmptyState, PageHeader, TextField } from '@ishtar-sink/vega';
import { useState } from 'react';
import { useForm } from 'react-hook-form';
import { useTranslation } from 'react-i18next';
import styles from '../components/column-arithmetic.module.css';
import { ColumnArithmeticWalkthrough } from '../components/column-arithmetic-walkthrough';
import { parseArithmeticInput } from './parse-arithmetic-input';
import type { ParsedArithmetic } from './parse-arithmetic-input';

/** O resultado da conta lida: os passos, ou um aviso sem tom de erro (RN-14). */
function PracticeResult({ parsed }: { parsed: ParsedArithmetic | null }) {
  const { t } = useTranslation('column-arithmetic');
  if (!parsed) {
    return (
      <EmptyState title={t('practice.emptyTitle')} description={t('practice.emptyDescription')} />
    );
  }
  if (parsed.kind === 'ok') {
    return (
      <ColumnArithmeticWalkthrough
        operation={parsed.operation}
        left={parsed.left}
        right={parsed.right}
      />
    );
  }
  if (parsed.code === 'division_by_zero') {
    return (
      <Callout tone="info" live="polite" title={t('practice.divisionByZeroTitle')}>
        {t('errors.division_by_zero')}
      </Callout>
    );
  }
  const message =
    parsed.code === 'invalid_expression'
      ? t('practice.invalidExpression')
      : t(`errors.${parsed.code}`);
  return (
    <Callout tone="neutral" live="polite" title={t('practice.problemTitle')}>
      {message}
    </Callout>
  );
}

/** Tela "Treinar contas": a conta digitada vira o passo a passo do motor (RF-36, FA-08). */
export function PracticeArithmeticPage() {
  const { t } = useTranslation('column-arithmetic');
  const form = useForm<{ expression: string }>({ defaultValues: { expression: '' } });
  const [parsed, setParsed] = useState<ParsedArithmetic | null>(null);

  return (
    <div className={styles.stack}>
      <PageHeader title={t('practice.title')} subtitle={t('practice.description')} />
      <form
        className={styles.inputRow}
        noValidate
        onSubmit={(event) => {
          void form.handleSubmit(({ expression }) => {
            setParsed(parseArithmeticInput(expression));
          })(event);
        }}
      >
        <TextField
          label={t('practice.inputLabel')}
          help={t('practice.inputHelp')}
          inputMode="text"
          autoComplete="off"
          {...form.register('expression')}
        />
        <Button variant="primary" size="lg" type="submit">
          {t('practice.submit')}
        </Button>
      </form>
      <PracticeResult parsed={parsed} />
    </div>
  );
}
