import type { QueryClient } from '@tanstack/react-query';
import { createRoute, createRouter } from '@tanstack/react-router';
import { previewLayoutRoutes, previewRoutes } from './preview-routes';
import { appLayoutRoute, rootRoute } from './root-routes';
import { UpcomingScreen } from './screen-states';

export { appLayoutRoute, rootRoute } from './root-routes';
export type { RouterContext } from './root-routes';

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

const routeTree = rootRoute.addChildren([
  appLayoutRoute.addChildren([
    todayRoute,
    studyRoute,
    reviewRoute,
    mockExamsRoute,
    settingsRoute,
    ...(import.meta.env.DEV ? previewLayoutRoutes : []),
  ]),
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
