import { screen, within } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { AppLayout } from './app-shell';
import { renderScreen } from '../test/render-screen';

async function renderLayout(width: number, url = '/') {
  globalThis.__viewportWidth = width;
  return renderScreen(<AppLayout />, { url, routePath: '/' });
}

describe('AppLayout', () => {
  it('shows the four destinations in the sidebar from 720 px', async () => {
    await renderLayout(1280);
    const nav = screen.getByRole('navigation', { name: 'Principal' });
    expect(
      within(nav)
        .getAllByRole('link')
        .map((l) => l.textContent),
    ).toEqual(['Hoje', 'Estudar', 'Revisar', 'Simulados']);
    expect(screen.getByRole('complementary')).toBeInTheDocument();
  });

  it('shows the bottom nav below 720 px', async () => {
    await renderLayout(360);
    expect(screen.queryByRole('complementary')).not.toBeInTheDocument();
    const nav = screen.getByRole('navigation', { name: 'Principal' });
    expect(within(nav).getAllByRole('link')).toHaveLength(4);
    expect(screen.getByRole('button', { name: 'Menu da conta' })).toBeInTheDocument();
  });

  it('marks the current destination with aria-current', async () => {
    await renderLayout(1280, '/');
    const nav = screen.getByRole('navigation', { name: 'Principal' });
    expect(within(nav).getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
    expect(within(nav).getByRole('link', { name: 'Estudar' })).not.toHaveAttribute('aria-current');
  });

  it('marks Estudar as current on a topic page', async () => {
    const { isCurrentSection, NAV_SECTIONS } = await import('./nav-sections');
    const study = NAV_SECTIONS.find((s) => s.id === 'study');
    expect(study && isCurrentSection(study, '/topics/fractions')).toBe(true);
    expect(study && isCurrentSection(study, '/review')).toBe(false);
  });

  it('shows the source code link in the footer', async () => {
    await renderLayout(1280);
    expect(screen.getByRole('link', { name: 'Código-fonte desta versão' })).toBeInTheDocument();
  });

  it('has no axe violations', async () => {
    for (const width of [360, 1280]) {
      const { container, unmount } = await renderLayout(width);
      expect(await axe(container)).toHaveNoViolations();
      unmount();
    }
  });
});
