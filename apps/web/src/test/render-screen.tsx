import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  RouterProvider,
  useLocation,
} from '@tanstack/react-router';
import { act, render } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { Suspense } from 'react';
import type { ReactElement } from 'react';
import { I18nextProvider } from 'react-i18next';
import { createI18n } from '../i18n/pt-br';
import type { Namespace } from '../i18n/pt-br';

interface RenderScreenOptions {
  namespaces?: Namespace[];
  routePath?: string;
  url?: string;
}

/** Monta i18n, QueryClient e um roteador em memória para os testes de tela. */
export async function renderScreen(ui: ReactElement, options: RenderScreenOptions = {}) {
  const { namespaces = [], routePath = '/', url } = options;
  const i18n = await createI18n(['common', ...namespaces]);
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

  const rootRoute = createRootRoute();
  const screenRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: routePath,
    component: () => ui,
  });
  const fallbackRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '$',
    component: () => <NavigatedPath />,
  });
  const router = createRouter({
    routeTree: rootRoute.addChildren([screenRoute, fallbackRoute]),
    history: createMemoryHistory({ initialEntries: [url ?? routePath] }),
  });

  // A montagem e o carregamento do roteador atualizam estado de forma assíncrona: dentro de
  // act, os testes não emitem o aviso "not wrapped in act(...)".
  const renderResult = await act(() =>
    render(
      <I18nextProvider i18n={i18n}>
        <QueryClientProvider client={queryClient}>
          <Suspense fallback={null}>
            <RouterProvider router={router} />
          </Suspense>
        </QueryClientProvider>
      </I18nextProvider>,
    ),
  );
  await act(() => router.load());
  return { user: userEvent.setup(), router, queryClient, ...renderResult };
}

function NavigatedPath() {
  const { pathname } = useLocation();
  return <p data-testid="navigated">{pathname}</p>;
}
