import { zodResolver } from '@hookform/resolvers/zod';
import { Button, Callout, TextField } from '@ishtar-sink/vega';
import { useMutation } from '@tanstack/react-query';
import { Link, useNavigate } from '@tanstack/react-router';
import { useForm } from 'react-hook-form';
import { useTranslation } from 'react-i18next';
import { z } from 'zod';
import { ApiProblem } from '../../app/api/client';
import { createAdminAccount, describeProblem } from './onboarding-api';
import { OnboardingLayout } from './onboarding-layout';
import styles from './onboarding-layout.module.css';

// As mensagens são chaves do namespace `onboarding`, traduzidas na tela.
const setupSchema = z.object({
  name: z.string().trim().min(1, 'validation.required').max(80, 'validation.required'),
  email: z.email('validation.email'),
  password: z.string().min(12, 'validation.passwordLength'),
});

type SetupForm = z.infer<typeof setupSchema>;

/** Cadastro da conta de administração no primeiro acesso (RF-01). */
export function SetupScreen() {
  const { t } = useTranslation('onboarding');
  const navigate = useNavigate();
  const form = useForm<SetupForm>({
    resolver: zodResolver(setupSchema),
    defaultValues: { name: '', email: '', password: '' },
  });
  const mutation = useMutation({
    mutationFn: createAdminAccount,
    onSuccess: () => navigate({ to: '/setup/totp' }),
  });
  const { errors } = form.formState;
  const problem = mutation.error ? describeProblem(mutation.error) : null;
  const alreadyDone =
    mutation.error instanceof ApiProblem && mutation.error.code === 'setup_already_done';

  return (
    <OnboardingLayout step={1}>
      <header className={styles.heading}>
        <h1>{t('setup.title')}</h1>
        <p>{t('setup.intro')}</p>
      </header>
      {problem && (
        <Callout
          tone="neutral"
          action={alreadyDone ? <Link to="/sign-in">{t('setup.signInLink')}</Link> : undefined}
        >
          {t(problem.key, problem.params)}
        </Callout>
      )}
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
          label={t('setup.name')}
          autoComplete="name"
          error={errors.name?.message && t(errors.name.message)}
          {...form.register('name')}
        />
        <TextField
          label={t('setup.email')}
          type="email"
          autoComplete="email"
          error={errors.email?.message && t(errors.email.message)}
          {...form.register('email')}
        />
        <TextField
          label={t('setup.password')}
          type="password"
          autoComplete="new-password"
          help={t('setup.passwordHelp')}
          error={errors.password?.message && t(errors.password.message)}
          {...form.register('password')}
        />
        <Button variant="primary" size="lg" block type="submit" loading={mutation.isPending}>
          {mutation.isPending ? t('setup.submitting') : t('setup.submit')}
        </Button>
      </form>
    </OnboardingLayout>
  );
}
