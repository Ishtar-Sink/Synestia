import { zodResolver } from '@hookform/resolvers/zod';
import { Button, Callout, TextField } from '@ishtar-sink/vega';
import { useMutation, useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useForm } from 'react-hook-form';
import { useTranslation } from 'react-i18next';
import { z } from 'zod';
import { ScreenState } from '../../app/screen-states';
import { confirmTotp, describeProblem, startTotpSetup } from './onboarding-api';
import { OnboardingLayout } from './onboarding-layout';
import styles from './onboarding-layout.module.css';
import { TotpQrCode } from './totp-qr-code';

export const totpCodeSchema = z.string().regex(/^\d{6}$/, 'validation.totpCode');
const totpFormSchema = z.object({ code: totpCodeSchema });
type TotpForm = z.infer<typeof totpFormSchema>;

/** Configuração obrigatória do 2FA antes de liberar o estudo (RF-02). */
export function TotpSetupScreen() {
  const { t } = useTranslation('onboarding');
  const navigate = useNavigate();
  // Pedir o segredo de novo troca o segredo no servidor: uma vez por visita à tela.
  const secretQuery = useQuery({
    queryKey: ['totp-setup'],
    queryFn: startTotpSetup,
    staleTime: Infinity,
  });
  const form = useForm<TotpForm>({
    resolver: zodResolver(totpFormSchema),
    defaultValues: { code: '' },
  });
  const confirmation = useMutation({ mutationFn: confirmTotp });
  const recoveryCodes = confirmation.data?.recovery_codes;

  if (recoveryCodes) {
    return (
      <OnboardingLayout step={2}>
        <Callout tone="info" title={t('totp.recoveryTitle')}>
          <p>{t('totp.recoveryDescription')}</p>
          <ul className={styles.codes}>
            {recoveryCodes.map((code) => (
              <li key={code}>
                <code>{code}</code>
              </li>
            ))}
          </ul>
        </Callout>
        <Button
          variant="primary"
          size="lg"
          block
          onClick={() => void navigate({ to: '/target-date', search: { onboarding: true } })}
        >
          {t('totp.recoveryContinue')}
        </Button>
      </OnboardingLayout>
    );
  }

  const problem = confirmation.error ? describeProblem(confirmation.error) : null;
  const codeError = form.formState.errors.code?.message;

  return (
    <OnboardingLayout step={2}>
      <header className={styles.heading}>
        <h1>{t('totp.title')}</h1>
        <p>{t('totp.intro')}</p>
      </header>
      <ScreenState query={secretQuery} loadingRows={6}>
        {(setup) => (
          <div className={styles.form}>
            {setup.otpauth_uri && (
              <div className={styles.qr}>
                <TotpQrCode uri={setup.otpauth_uri} label={t('totp.qrLabel')} />
              </div>
            )}
            <p className={styles.manualKey}>
              {t('totp.manualKey')} <code>{setup.secret}</code>
            </p>
            {problem && <Callout tone="neutral">{t(problem.key, problem.params)}</Callout>}
            <form
              className={styles.form}
              noValidate
              onSubmit={(event) => {
                void form.handleSubmit((values) => {
                  confirmation.mutate(values);
                })(event);
              }}
            >
              <TextField
                label={t('totp.code')}
                inputMode="numeric"
                autoComplete="one-time-code"
                maxLength={6}
                error={codeError && t(codeError)}
                {...form.register('code')}
              />
              <Button
                variant="primary"
                size="lg"
                block
                type="submit"
                loading={confirmation.isPending}
              >
                {t('totp.submit')}
              </Button>
            </form>
          </div>
        )}
      </ScreenState>
    </OnboardingLayout>
  );
}
