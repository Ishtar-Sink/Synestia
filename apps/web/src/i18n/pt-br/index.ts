import i18next from 'i18next';
import ICU from 'i18next-icu';
import { initReactI18next } from 'react-i18next';

/** Cada feature acrescenta a sua linha; o namespace só é baixado quando pedido. */
export const namespaceLoaders = {
  common: () => import('./common.json'),
  'column-arithmetic': () => import('./column-arithmetic.json'),
  onboarding: () => import('./onboarding.json'),
} satisfies Record<string, () => Promise<{ default: Record<string, unknown> }>>;

export type Namespace = keyof typeof namespaceLoaders;

function isNamespace(value: string): value is Namespace {
  return value in namespaceLoaders;
}

const lazyBackend = {
  type: 'backend' as const,
  init() {},
  read(
    _language: string,
    namespace: string,
    callback: (error: Error | null, data?: Record<string, unknown>) => void,
  ) {
    if (!isNamespace(namespace)) {
      callback(new Error(`unknown namespace: ${namespace}`));
      return;
    }
    namespaceLoaders[namespace]().then(
      (module) => {
        callback(null, module.default);
      },
      (error: unknown) => {
        callback(error instanceof Error ? error : new Error(String(error)));
      },
    );
  },
};

export async function createI18n(initialNamespaces: Namespace[] = ['common']) {
  const instance = i18next.createInstance();
  await instance
    .use(ICU)
    .use(initReactI18next)
    .use(lazyBackend)
    .init({
      lng: 'pt-BR',
      fallbackLng: 'pt-BR',
      ns: initialNamespaces,
      defaultNS: 'common',
      interpolation: { escapeValue: false },
      react: { useSuspense: true },
    });
  return instance;
}
