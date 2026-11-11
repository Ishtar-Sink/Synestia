import { zodResolver } from '@hookform/resolvers/zod';
import { Button, Callout, DateField, TextField } from '@ishtar-sink/vega';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useNavigate, useSearch } from '@tanstack/react-router';
import { useMemo } from 'react';
import { Controller, useForm } from 'react-hook-form';
import { useTranslation } from 'react-i18next';
import { z } from 'zod';
import { ScreenState } from '../../app/screen-states';
import type { Profile } from './onboarding-api';
import { describeProblem, fetchProfile, removeTargetDate, saveTargetDate } from './onboarding-api';
import { OnboardingLayout } from './onboarding-layout';
import styles from './onboarding-layout.module.css';
import { PROFILE_QUERY_KEY } from './session-guard';

/** Hoje no fuso do navegador, em `AAAA-MM-DD` ([project/code-style-05]). */
function todayInBrowserZone(): string {
  const { timeZone } = Intl.DateTimeFormat().resolvedOptions();
  return new Intl.DateTimeFormat('en-CA', { timeZone }).format(new Date());
}

function targetDateSchema(today: string) {
  return z.object({
    date: z
      .string()
      .min(1, 'validation.required')
      .refine((date) => date >= today, 'validation.pastDate'),
    exam_name: z.string().trim().min(1, 'validation.required').max(80, 'validation.required'),
  });
}

type TargetDateForm = z.infer<ReturnType<typeof targetDateSchema>>;

/** Data-alvo e nome da prova: definir, mudar, remover ou pular (RF-09). */
export function TargetDateScreen() {
  const { t } = useTranslation('onboarding');
  const search: { onboarding?: unknown } = useSearch({ strict: false });
  const onboarding = search.onboarding === true;
  const profileQuery = useQuery({ queryKey: PROFILE_QUERY_KEY, queryFn: fetchProfile });

  return (
    <OnboardingLayout step={onboarding ? 3 : undefined}>
      <header className={styles.heading}>
        <h1>{t('targetDate.title')}</h1>
        <p>{t('targetDate.intro')}</p>
      </header>
      <ScreenState query={profileQuery} loadingRows={3}>
        {(profile) => <TargetDateFormView profile={profile} onboarding={onboarding} />}
      </ScreenState>
    </OnboardingLayout>
  );
}

function TargetDateFormView({ profile, onboarding }: { profile: Profile; onboarding: boolean }) {
  const { t } = useTranslation('onboarding');
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const today = useMemo(() => todayInBrowserZone(), []);
  const form = useForm<TargetDateForm>({
    resolver: zodResolver(targetDateSchema(today)),
    defaultValues: {
      date: profile.target_date ?? '',
      exam_name: profile.target_exam_name ?? '',
    },
  });
  const afterChange = async () => {
    await queryClient.invalidateQueries({ queryKey: PROFILE_QUERY_KEY });
    if (onboarding) await navigate({ to: '/' });
  };
  const save = useMutation({ mutationFn: saveTargetDate, onSuccess: afterChange });
  const remove = useMutation({
    mutationFn: removeTargetDate,
    onSuccess: async () => {
      form.reset({ date: '', exam_name: '' });
      await afterChange();
    },
  });
  const failure = save.error ?? remove.error;
  const problem = failure ? describeProblem(failure) : null;
  const { errors } = form.formState;

  return (
    <form
      className={styles.form}
      noValidate
      onSubmit={(event) => {
        void form.handleSubmit((values) => {
          remove.reset();
          save.mutate(values);
        })(event);
      }}
    >
      {problem && <Callout tone="neutral">{t(problem.key, problem.params)}</Callout>}
      {save.isSuccess && (
        <Callout tone="success" live="polite">
          {t('targetDate.saved')}
        </Callout>
      )}
      {remove.isSuccess && (
        <Callout tone="success" live="polite">
          {t('targetDate.removed')}
        </Callout>
      )}
      <Controller
        control={form.control}
        name="date"
        render={({ field }) => (
          <DateField
            label={t('targetDate.date')}
            value={field.value}
            onChange={field.onChange}
            onBlur={field.onBlur}
            today={today}
            labels={{
              placeholder: t('targetDate.picker.placeholder'),
              today: t('targetDate.picker.today'),
              clear: t('targetDate.picker.clear'),
              previous: t('targetDate.picker.previous'),
              next: t('targetDate.picker.next'),
              todayMarker: t('targetDate.picker.todayMarker'),
            }}
            error={errors.date?.message && t(errors.date.message)}
          />
        )}
      />
      <TextField
        label={t('targetDate.examName')}
        help={t('targetDate.examNameHelp')}
        error={errors.exam_name?.message && t(errors.exam_name.message)}
        {...form.register('exam_name')}
      />
      <Button variant="primary" size="lg" block type="submit" loading={save.isPending}>
        {onboarding ? t('targetDate.save') : t('targetDate.saveEdit')}
      </Button>
      {onboarding && (
        <Button variant="ghost" block onClick={() => void navigate({ to: '/' })}>
          {t('targetDate.skip')}
        </Button>
      )}
      {!onboarding && profile.target_date && !remove.isSuccess && (
        <Button
          variant="ghost"
          block
          loading={remove.isPending}
          onClick={() => {
            save.reset();
            remove.mutate();
          }}
        >
          {t('targetDate.remove')}
        </Button>
      )}
    </form>
  );
}
