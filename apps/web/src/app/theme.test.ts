import { applyTheme, readPreferredTheme, toggleTheme } from './theme';

describe('theme', () => {
  it('uses the stored theme', () => {
    localStorage.setItem('synestia-theme', 'dark');
    expect(readPreferredTheme()).toBe('dark');
  });

  it('falls back to prefers-color-scheme without a stored choice', () => {
    expect(readPreferredTheme()).toBe('light');
    globalThis.__prefersDark = true;
    expect(readPreferredTheme()).toBe('dark');
  });

  it('toggles and stores the theme', () => {
    applyTheme('light');
    expect(toggleTheme()).toBe('dark');
    expect(document.documentElement.dataset.theme).toBe('dark');
    expect(localStorage.getItem('synestia-theme')).toBe('dark');
    expect(toggleTheme()).toBe('light');
  });
});
