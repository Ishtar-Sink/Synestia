import { LoadingState } from '@ishtar-sink/vega';
import type { QueryClient } from '@tanstack/react-query';
import { createRoute, createRouter, lazyRouteComponent } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { requireSession } from '../features/onboarding/session-guard';
import { previewLayoutRoutes, previewRoutes } from './preview-routes';
import { appLayoutRoute, rootRoute } from './root-routes';
import { UpcomingScreen } from './screen-states';

export { appLayoutRoute, rootRoute } from './root-routes';
export type { RouterContext } from './root-routes';

export const setupRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/setup',
  component: lazyRouteComponent(() => import('../features/onboarding/setup-screen'), 'SetupScreen'),
});
export const totpSetupRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/setup/totp',
  component: lazyRouteComponent(
    () => import('../features/onboarding/totp-setup-screen'),
    'TotpSetupScreen',
  ),
});
export const signInRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/sign-in',
  component: lazyRouteComponent(
    () => import('../features/onboarding/sign-in-screen'),
    'SignInScreen',
  ),
});
export const targetDateRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/target-date',
  validateSearch: (search: Record<string, unknown>): { onboarding?: boolean } =>
    search.onboarding === true ? { onboarding: true } : {},
  beforeLoad: requireSession,
  component: lazyRouteComponent(
    () => import('../features/onboarding/target-date-screen'),
    'TargetDateScreen',
  ),
});

// Cada tarefa de tela troca o `component` da sua rota por
// `lazyRouteComponent(() => import('../features/<feature>/<tela>'), '<Tela>')`.
export const todayRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/',
  component: UpcomingScreen,
});
export const studyRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/study',
  component: UpcomingScreen,
});
export const reviewRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/review',
  component: UpcomingScreen,
});
export const mockExamsRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/mock-exams',
  component: UpcomingScreen,
});
export const settingsRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/settings',
  component: UpcomingScreen,
});

/** Enquanto o código de uma tela carrega; o `t` só existe dentro de um componente. */
function RoutePending() {
  const { t } = useTranslation();
  return <LoadingState label={t('states.loading')} rows={3} />;
}

export const arithmeticPracticeRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/arithmetic-practice',
  component: lazyRouteComponent(
    () => import('../features/column-arithmetic/practice/practice-arithmetic-page'),
    'PracticeArithmeticPage',
  ),
  pendingComponent: RoutePending,
  pendingMs: 0,
});

const routeTree = rootRoute.addChildren([
  appLayoutRoute.addChildren([
    todayRoute,
    studyRoute,
    reviewRoute,
    mockExamsRoute,
    settingsRoute,
    arithmeticPracticeRoute,
    ...(import.meta.env.DEV ? previewLayoutRoutes : []),
  ]),
  setupRoute,
  totpSetupRoute,
  signInRoute,
  targetDateRoute,
  ...(import.meta.env.DEV ? previewRoutes : []),
]);

export function createAppRouter(queryClient: QueryClient) {
  return createRouter({ routeTree, context: { queryClient }, defaultPreload: 'intent' });
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof createAppRouter>;
  }
}
