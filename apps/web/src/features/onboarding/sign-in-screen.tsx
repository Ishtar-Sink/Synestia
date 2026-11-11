import { zodResolver } from '@hookform/resolvers/zod';
import { Button, Callout, TextField } from '@ishtar-sink/vega';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useForm } from 'react-hook-form';
import { useTranslation } from 'react-i18next';
import { z } from 'zod';
import { describeProblem, signIn } from './onboarding-api';
import { OnboardingLayout } from './onboarding-layout';
import styles from './onboarding-layout.module.css';
import { PROFILE_QUERY_KEY } from './session-guard';
import { totpCodeSchema } from './totp-setup-screen';

const signInSchema = z.object({
  email: z.email('validation.email'),
  password: z.string().min(1, 'validation.required'),
  totp: totpCodeSchema,
});

type SignInForm = z.infer<typeof signInSchema>;

/** Login com e-mail, senha e o código do app autenticador (RF-03). */
export function SignInScreen() {
  const { t } = useTranslation('onboarding');
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const form = useForm<SignInForm>({
    resolver: zodResolver(signInSchema),
    defaultValues: { email: '', password: '', totp: '' },
  });
  const mutation = useMutation({
    mutationFn: signIn,
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: PROFILE_QUERY_KEY });
      await navigate({ to: '/' });
    },
  });
  const { errors } = form.formState;
  const problem = mutation.error ? describeProblem(mutation.error) : null;

  return (
    <OnboardingLayout>
      <header className={styles.heading}>
        <h1>{t('signIn.title')}</h1>
      </header>
      {problem && <Callout tone="neutral">{t(problem.key, problem.params)}</Callout>}
      <form
        className={styles.form}
        noValidate
        onSubmit={(event) => {
          void form.handleSubmit((values) => {
            mutation.mutate(values);
          })(event);
        }}
      >
        <TextField
          label={t('signIn.email')}
          type="email"
          autoComplete="username"
          error={errors.email?.message && t(errors.email.message)}
          {...form.register('email')}
        />
        <TextField
          label={t('signIn.password')}
          type="password"
          autoComplete="current-password"
          error={errors.password?.message && t(errors.password.message)}
          {...form.register('password')}
        />
        <TextField
          label={t('signIn.code')}
          inputMode="numeric"
          autoComplete="one-time-code"
          maxLength={6}
          error={errors.totp?.message && t(errors.totp.message)}
          {...form.register('totp')}
        />
        <Button variant="primary" size="lg" block type="submit" loading={mutation.isPending}>
          {t('signIn.submit')}
        </Button>
      </form>
    </OnboardingLayout>
  );
}
