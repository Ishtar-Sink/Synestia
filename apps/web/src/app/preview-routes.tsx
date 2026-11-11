import { Button, Checkbox } from '@ishtar-sink/vega';
import { createRoute, useNavigate, useSearch } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ApiProblem } from './api/client';
import { FocusLayout } from './focus-layout';
import { appLayoutRoute, rootRoute } from './root-routes';
import { ScreenState } from './screen-states';

// Rotas só de desenvolvimento: dão aos prints e ao e2e o modo foco e os estados de tela antes de
// existirem telas com dados.

function FocusPreview() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { pending } = useSearch({ strict: false });
  const [hasPendingAnswer, setHasPendingAnswer] = useState(pending === true);

  return (
    <FocusLayout
      title={t('preview.focusTitle')}
      position={{ current: 3, total: 8 }}
      progress={{ value: 3, max: 8, label: t('focus.position', { current: 3, total: 8 }) }}
      hasPendingAnswer={hasPendingAnswer}
      onExit={() => void navigate({ to: '/' })}
      action={
        <Button size="lg" block>
          {t('preview.focusAction')}
        </Button>
      }
    >
      <p>{t('preview.focusBody')}</p>
      <Checkbox
        label={t('preview.focusOption')}
        checked={hasPendingAnswer}
        onChange={(event) => {
          setHasPendingAnswer(event.target.checked);
        }}
      />
    </FocusLayout>
  );
}

function StatesPreview() {
  const { t } = useTranslation();
  const { state } = statesPreviewRoute.useParams();
  const refetch = () => Promise.resolve({} as never);
  const query =
    state === 'loading'
      ? ({ status: 'pending', data: undefined, error: null, refetch } as const)
      : state === 'error'
        ? ({
            status: 'error',
            data: undefined,
            error: new ApiProblem(500, { code: 'unknown' }),
            refetch,
          } as const)
        : ({ status: 'success', data: [] as string[], error: null, refetch } as const);

  return (
    <ScreenState
      query={query}
      isEmpty={(data) => data.length === 0}
      empty={{ title: t('preview.emptyTitle'), description: t('preview.emptyDescription') }}
    >
      {() => null}
    </ScreenState>
  );
}

const focusPreviewRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/__preview/focus',
  validateSearch: (search: Record<string, unknown>): { pending: boolean } => ({
    pending: search.pending === true || search.pending === 'true',
  }),
  component: FocusPreview,
});

const statesPreviewRoute = createRoute({
  getParentRoute: () => appLayoutRoute,
  path: '/__preview/states/$state',
  component: StatesPreview,
});

export const previewRoutes = [focusPreviewRoute];
export const previewLayoutRoutes = [statesPreviewRoute];
