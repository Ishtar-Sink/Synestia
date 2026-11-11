import '@ishtar-sink/vega/tokens.css';
import '@ishtar-sink/vega/styles.css';
import './global.css';
import { QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider } from '@tanstack/react-router';
import { StrictMode, Suspense } from 'react';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { createI18n } from '../i18n/pt-br';
import { createQueryClient } from './query-client';
import { createAppRouter } from './routes';
import { applyTheme, readPreferredTheme } from './theme';

applyTheme(readPreferredTheme());

const queryClient = createQueryClient();
const i18n = await createI18n();
const router = createAppRouter(queryClient);

const container = document.getElementById('root');
if (!container) throw new Error('root element missing');

createRoot(container).render(
  <StrictMode>
    <I18nextProvider i18n={i18n}>
      <QueryClientProvider client={queryClient}>
        <Suspense fallback={null}>
          <RouterProvider router={router} />
        </Suspense>
      </QueryClientProvider>
    </I18nextProvider>
  </StrictMode>,
);
