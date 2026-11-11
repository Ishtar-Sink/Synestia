import { ErrorState } from '@ishtar-sink/vega';
import type { QueryClient } from '@tanstack/react-query';
import { Outlet, createRootRouteWithContext, createRoute, useRouter } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { requireSession } from '../features/onboarding/session-guard';
import type { AccountSummary } from './account-menu';
import { AppLayout } from './app-shell';

export interface RouterContext {
  queryClient: QueryClient;
  session?: { account: AccountSummary; signOut: () => Promise<void> };
}

export const rootRoute = createRootRouteWithContext<RouterContext>()({
  component: () => <Outlet />,
});

/** Falha do servidor ao conferir a sessão: o shell não abre, e a pessoa pode tentar de novo. */
function SessionErrorScreen() {
  const { t } = useTranslation();
  const router = useRouter();
  return (
    <main id="main">
      <ErrorState
        title={t('states.error.title')}
        description={t('errors.unknown')}
        retryLabel={t('states.error.retry')}
        onRetry={() => void router.invalidate()}
      />
    </main>
  );
}

// O shell só abre com sessão e 2FA confirmados (RF-02); a guarda preenche `session` no contexto.
export const appLayoutRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: '_app',
  beforeLoad: async ({ context }) => ({ session: await requireSession({ context }) }),
  errorComponent: SessionErrorScreen,
  component: AppLayout,
});
