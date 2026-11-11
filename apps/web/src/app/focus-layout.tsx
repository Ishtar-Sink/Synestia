import { ConfirmDialog, FocusHeader } from '@ishtar-sink/vega';
import { useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import styles from './focus-layout.module.css';

interface FocusLayoutProps {
  title: string;
  position?: { current: number; total: number };
  progress?: { value: number; max: number; label: string };
  hasPendingAnswer?: boolean;
  onExit: () => void;
  action: ReactNode;
  children: ReactNode;
}

/** Modo foco: sem a navegação do app, com a ação principal fixa embaixo (RF-18, RF-19). */
export function FocusLayout({
  title,
  position,
  progress,
  hasPendingAnswer = false,
  onExit,
  action,
  children,
}: FocusLayoutProps) {
  const { t } = useTranslation();
  const [confirming, setConfirming] = useState(false);

  function requestExit() {
    if (hasPendingAnswer) setConfirming(true);
    else onExit();
  }

  return (
    <div className={styles.root}>
      <FocusHeader
        className={styles.header}
        title={title}
        position={position ? `${String(position.current)}/${String(position.total)}` : undefined}
        progress={progress}
        labels={{ exit: t('focus.exit') }}
        onExit={requestExit}
      />
      <main id="main" tabIndex={-1} className={styles.body}>
        {children}
      </main>
      <footer className={styles.action}>{action}</footer>
      <ConfirmDialog
        open={confirming}
        title={t('focus.leaveTitle')}
        description={t('focus.leaveDescription')}
        confirmLabel={t('focus.leaveConfirm')}
        cancelLabel={t('focus.leaveCancel')}
        onConfirm={onExit}
        onCancel={() => {
          setConfirming(false);
        }}
      />
    </div>
  );
}
