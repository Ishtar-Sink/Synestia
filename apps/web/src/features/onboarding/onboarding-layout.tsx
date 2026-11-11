import { BrandLogo, Card } from '@ishtar-sink/vega';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { SynestiaMark } from '../../app/app-shell';
import { FooterCredits } from '../../app/footer-credits';
import styles from './onboarding-layout.module.css';

interface OnboardingLayoutProps {
  step?: number;
  total?: number;
  children: ReactNode;
}

/** Cartão centrado do primeiro acesso e do login, fora do shell do app. */
export function OnboardingLayout({ step, total = 3, children }: OnboardingLayoutProps) {
  const { t } = useTranslation(['onboarding', 'common']);
  return (
    <main id="main" tabIndex={-1} className={styles.page}>
      <Card as="section" className={styles.card}>
        <BrandLogo name={t('common:brand.name')} mark={<SynestiaMark />} />
        {step !== undefined && (
          <div className={styles.steps}>
            <ol aria-hidden="true" className={styles.track}>
              {Array.from({ length: total }, (_, index) => (
                <li key={index} className={index < step ? styles.done : styles.pending} />
              ))}
            </ol>
            <p className={styles.position}>{t('steps.position', { current: step, total })}</p>
          </div>
        )}
        {children}
      </Card>
      <FooterCredits />
    </main>
  );
}
