import type { QueryClient } from '@tanstack/react-query';
import { redirect } from '@tanstack/react-router';
import { ApiProblem } from '../../app/api/client';
import type { AccountSummary } from '../../app/account-menu';
import { fetchProfile, fetchSessions, fetchSetupStatus, signOut } from './onboarding-api';

export const PROFILE_QUERY_KEY = ['account'] as const;

export interface Session {
  account: AccountSummary;
  signOut: () => Promise<void>;
}

export async function loadSession(queryClient: QueryClient): Promise<Session> {
  const profile = await queryClient.query({
    queryKey: PROFILE_QUERY_KEY,
    queryFn: fetchProfile,
  });
  return {
    account: { name: profile.name },
    signOut: async () => {
      const sessions = await fetchSessions();
      const current = sessions.find((session) => session.current);
      if (current) await signOut(current.id);
      queryClient.removeQueries();
    },
  };
}

/** Sem sessão válida, leva ao cadastro, ao login ou à configuração do TOTP (RF-01, RF-02). */
export async function requireSession({
  context,
}: {
  context: { queryClient: QueryClient };
}): Promise<Session> {
  try {
    return await loadSession(context.queryClient);
  } catch (error) {
    if (!(error instanceof ApiProblem)) throw error;
    if (error.code === 'totp_required') redirect({ to: '/setup/totp', throw: true });
    if (error.code !== 'unauthenticated') throw error;
    // O estado da instância só é consultado depois de um 401, para não somar uma requisição a
    // cada navegação.
    const { needed } = await fetchSetupStatus();
    redirect({ to: needed ? '/setup' : '/sign-in', throw: true });
    throw error;
  }
}
