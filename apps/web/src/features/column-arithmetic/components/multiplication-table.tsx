import { Disclosure, LightbulbIcon } from '@ishtar-sink/vega';
import { useTranslation } from 'react-i18next';

const MULTIPLIERS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const numberFormat = new Intl.NumberFormat('pt-BR');

/** A tabuada do divisor, fechada até o aluno pedir (RF-37). */
export function MultiplicationTable({ factor }: { factor: string }) {
  const { t } = useTranslation('column-arithmetic');
  // O fator chega no formato do pacote: ponto de milhar e vírgula decimal.
  const value = Number(factor.replaceAll('.', '').replace(',', '.'));

  return (
    <Disclosure title={t('table.title', { factor })} icon={<LightbulbIcon />} defaultOpen={false}>
      <ol>
        {MULTIPLIERS.map((multiplier) => (
          <li key={multiplier}>
            {t('table.row', {
              factor,
              multiplier: String(multiplier),
              product: numberFormat.format(value * multiplier),
            })}
          </li>
        ))}
      </ol>
    </Disclosure>
  );
}
