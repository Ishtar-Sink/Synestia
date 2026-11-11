import {
  AppShell,
  BookOpenIcon,
  BrandLogo,
  HomeIcon,
  LayersIcon,
  TimerIcon,
  breakpoints,
} from '@ishtar-sink/vega';
import type { NavItem } from '@ishtar-sink/vega';
import { Link, Outlet, useRouteContext, useRouterState } from '@tanstack/react-router';
import { useSyncExternalStore } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { AccountMenu } from './account-menu';
import styles from './app-shell.module.css';
import { FooterCredits } from './footer-credits';
import { NAV_SECTIONS, isCurrentSection } from './nav-sections';

const COMPACT_QUERY = `(max-width: ${String(breakpoints.md - 0.02)}px)`;

const ICONS: Record<string, ReactNode> = {
  today: <HomeIcon />,
  study: <BookOpenIcon />,
  review: <LayersIcon />,
  'mock-exams': <TimerIcon />,
};

function subscribeCompact(onChange: () => void) {
  const query = window.matchMedia(COMPACT_QUERY);
  query.addEventListener('change', onChange);
  return () => {
    query.removeEventListener('change', onChange);
  };
}

function readCompact() {
  return window.matchMedia(COMPACT_QUERY).matches;
}

export function SynestiaMark() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M11.5 4.5C10.5 3.2 9.3 2.7 8 2.7c-1.7 0-2.8.9-2.8 2.1 0 1.3 1.1 1.8 2.8 2.3 1.7.5 2.8 1 2.8 2.3 0 1.2-1.1 2.1-2.8 2.1-1.4 0-2.7-.6-3.7-1.8" />
    </svg>
  );
}

export function AppLayout() {
  const { t } = useTranslation();
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const { session } = useRouteContext({ strict: false });
  const compact = useSyncExternalStore(subscribeCompact, readCompact);

  const items: NavItem[] = NAV_SECTIONS.map((section) => ({
    id: section.id,
    label: t(section.labelKey),
    href: section.href,
    icon: ICONS[section.id],
    current: isCurrentSection(section, pathname),
  }));
  const brand = <BrandLogo name={t('brand.name')} mark={<SynestiaMark />} />;
  const menu = (
    <AccountMenu account={session?.account} onSignOut={session?.signOut} compact={compact} />
  );

  return (
    <AppShell
      mobileNav="bottom"
      labels={{ skipToContent: t('nav.skipToContent'), openMenu: t('nav.openMenu') }}
      sidebar={{
        brand,
        items,
        labels: { navigation: t('nav.label') },
        footer: compact ? null : menu,
        renderLink: (item, props) => (
          <Link to={item.href} className={props.className} aria-current={props['aria-current']}>
            {props.children}
          </Link>
        ),
      }}
      topbar={compact ? { start: brand, end: menu } : undefined}
    >
      <div className={styles.content}>
        <Outlet />
      </div>
      <FooterCredits />
    </AppShell>
  );
}
