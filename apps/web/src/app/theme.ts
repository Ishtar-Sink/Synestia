export type ThemeName = 'light' | 'dark';

const THEME_STORAGE_KEY = 'synestia-theme';

function isThemeName(value: string | null): value is ThemeName {
  return value === 'light' || value === 'dark';
}

function readStoredTheme(): ThemeName | null {
  try {
    const stored = localStorage.getItem(THEME_STORAGE_KEY);
    return isThemeName(stored) ? stored : null;
  } catch {
    return null;
  }
}

export function readPreferredTheme(): ThemeName {
  const stored = readStoredTheme();
  if (stored) return stored;
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

export function applyTheme(theme: ThemeName): void {
  document.documentElement.dataset.theme = theme;
}

export function toggleTheme(): ThemeName {
  const next: ThemeName = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  applyTheme(next);
  try {
    localStorage.setItem(THEME_STORAGE_KEY, next);
  } catch {
    // Sem armazenamento (modo privado): o tema vale só nesta sessão.
  }
  return next;
}
