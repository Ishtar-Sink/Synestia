import type { QueryClient } from '@tanstack/react-query';
import { Outlet, createRootRouteWithContext, createRoute } from '@tanstack/react-router';
import type { AccountSummary } from './account-menu';
import { AppLayout } from './app-shell';

export interface RouterContext {
  queryClient: QueryClient;
  session?: { account: AccountSummary; signOut: () => Promise<void> };
}

export const rootRoute = createRootRouteWithContext<RouterContext>()({
  component: () => <Outlet />,
});

export const appLayoutRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: '_app',
  component: AppLayout,
});
