import type { components } from '../../../src/app/api/schema';

type Schemas = components['schemas'];

function problem(status: number, code: string): Schemas['Problem'] {
  return { type: 'about:blank', title: code, status, code };
}

export const setupNeeded = { needed: true } satisfies Schemas['SetupStatus'];
export const setupDone = { needed: false } satisfies Schemas['SetupStatus'];

export const unauthenticated = problem(401, 'unauthenticated');
export const totpRequired = problem(403, 'totp_required');
export const invalidCredentials = problem(401, 'invalid_credentials');
export const setupAlreadyDone = problem(409, 'setup_already_done');

export const profileOk = {
  name: 'Victor',
  email: 'victor@exemplo.com',
  time_zone: 'America/Sao_Paulo',
  session_idle_minutes: 5,
  target_exam_name: 'IFRS 2027/1',
  target_date: '2026-12-06',
} satisfies Schemas['ProfileDto'];

export const profileWithoutTarget = {
  ...profileOk,
  target_exam_name: null,
  target_date: null,
} satisfies Schemas['ProfileDto'];

export const sessionsOk = [
  {
    id: '0193a000-0000-7000-8000-000000000001',
    current: true,
    user_agent: 'Chromium',
    created_at: '2026-11-10T15:00:00Z',
    last_seen_at: '2026-11-10T15:00:00Z',
  },
] satisfies Schemas['SessionDto'][];

export const sessionCreated = {
  session_id: '0193a000-0000-7000-8000-000000000001',
  totp_verified: false,
} satisfies Schemas['SessionCreated'];

export const totpSecret = {
  secret: 'JBSWY3DPEHPK3PXP',
  otpauth_uri: 'otpauth://totp/Synestia:victor@exemplo.com?secret=JBSWY3DPEHPK3PXP&issuer=Synestia',
} satisfies Schemas['TotpResponse'];

export const recoveryCodes = {
  recovery_codes: [
    '4F7K-2M9Q',
    '8RTX-5WJD',
    'C3NP-7HLB',
    'Q6ZE-1VGA',
    'J2YU-9KSF',
    'M8DW-4TRC',
    'X5PB-3NQH',
    'H9LG-6EAZ',
  ],
} satisfies Schemas['TotpResponse'];
