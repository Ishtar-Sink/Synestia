import {
  ChevronRightIcon,
  LogOutIcon,
  MenuButton,
  MoonIcon,
  SettingsIcon,
  SunIcon,
} from '@ishtar-sink/vega';
import type { MenuItem } from '@ishtar-sink/vega';
import { useRouter } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import styles from './account-menu.module.css';
import { toggleTheme } from './theme';
import type { ThemeName } from './theme';

export interface AccountSummary {
  name: string;
}

interface AccountMenuProps {
  account?: AccountSummary;
  compact?: boolean;
  onSignOut?: () => Promise<void>;
}

function currentTheme(): ThemeName {
  return document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light';
}

export function AccountMenu({ account, compact = false, onSignOut }: AccountMenuProps) {
  const { t } = useTranslation();
  const router = useRouter();
  const [theme, setTheme] = useState<ThemeName>(currentTheme);

  const name = account?.name ?? t('account.fallbackName');
  const initial = name.trim().charAt(0).toUpperCase();

  const items: MenuItem[] = [
    {
      id: 'settings',
      label: t('account.settings'),
      icon: <SettingsIcon />,
      onSelect: () => void router.navigate({ to: '/settings' }),
    },
    {
      id: 'theme',
      label: t('account.toggleTheme'),
      icon: theme === 'dark' ? <SunIcon /> : <MoonIcon />,
      onSelect: () => {
        setTheme(toggleTheme());
      },
    },
    {
      id: 'sign-out',
      label: t('account.signOut'),
      icon: <LogOutIcon />,
      tone: 'danger',
      onSelect: () => {
        void (async () => {
          await onSignOut?.();
          await router.invalidate();
        })();
      },
    },
  ];

  return (
    <MenuButton
      label={t('account.menuLabel')}
      placement={compact ? 'bottom-end' : 'right-end'}
      className={compact ? undefined : styles.side}
      triggerClassName={[styles.trigger, compact ? '' : styles.sideTrigger]
        .filter(Boolean)
        .join(' ')}
      items={items}
      trigger={
        <>
          <span aria-hidden="true" className={styles.avatar}>
            {initial}
          </span>
          {compact ? null : (
            <>
              <span className={styles.name}>{name}</span>
              <span aria-hidden="true" className={styles.chevron}>
                <ChevronRightIcon />
              </span>
            </>
          )}
        </>
      }
    />
  );
}
