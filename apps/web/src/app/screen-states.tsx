import type { UseQueryResult } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { EmptyState, ErrorState, LoadingState } from '@ishtar-sink/vega';
import { useTranslation } from 'react-i18next';
import { ApiProblem } from './api/client';

interface ScreenStateProps<T> {
  query: Pick<UseQueryResult<T>, 'status' | 'data' | 'error' | 'refetch'>;
  isEmpty?: (data: T) => boolean;
  empty?: { title: string; description: string; action?: ReactNode };
  loadingRows?: number;
  children: (data: T) => ReactNode;
}

function useErrorMessage() {
  const { t, i18n } = useTranslation();
  return (error: unknown): string => {
    if (error instanceof ApiProblem) {
      const key = `errors.${error.code}`;
      return i18n.exists(key) ? t(key) : t('errors.unknown');
    }
    if (error instanceof TypeError) return t('states.error.network');
    return t('errors.unknown');
  };
}

/** Os estados de uma tela com dados do servidor: carregando, erro, vazio e conteúdo. */
export function ScreenState<T>({
  query,
  isEmpty,
  empty,
  loadingRows = 4,
  children,
}: ScreenStateProps<T>) {
  const { t } = useTranslation();
  const messageFor = useErrorMessage();

  if (query.status === 'error') {
    return (
      <ErrorState
        title={t('states.error.title')}
        description={messageFor(query.error)}
        retryLabel={t('states.error.retry')}
        onRetry={() => void query.refetch()}
      />
    );
  }
  if (query.status === 'pending' || query.data === undefined) {
    return <LoadingState label={t('states.loading')} rows={loadingRows} />;
  }
  if (empty && isEmpty?.(query.data)) {
    return <EmptyState title={empty.title} description={empty.description} action={empty.action} />;
  }
  return <>{children(query.data)}</>;
}

/** Destino que ainda não tem tela: diz que ela chega em breve (RF-68). */
export function UpcomingScreen() {
  const { t } = useTranslation();
  return <EmptyState title={t('upcoming.title')} description={t('upcoming.description')} />;
}
