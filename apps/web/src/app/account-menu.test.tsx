import { screen } from '@testing-library/react';
import { AccountMenu } from './account-menu';
import { renderScreen } from '../test/render-screen';

const account = { name: 'Victor' };

describe('AccountMenu', () => {
  it('opens Configurações, Alternar tema and Sair from the name', async () => {
    const { user } = await renderScreen(<AccountMenu account={account} />);
    await user.click(screen.getByRole('button', { name: /Menu da conta/ }));
    const labels = screen.getAllByRole('menuitem').map((item) => item.textContent);
    expect(labels).toEqual(['Configurações', 'Alternar tema', 'Sair']);
  });

  it('toggles the theme from the menu', async () => {
    const { user } = await renderScreen(<AccountMenu account={account} />);
    await user.click(screen.getByRole('button', { name: /Menu da conta/ }));
    await user.click(screen.getByRole('menuitem', { name: 'Alternar tema' }));
    expect(document.documentElement.dataset.theme).toBe('dark');
    expect(localStorage.getItem('synestia-theme')).toBe('dark');
  });

  it('opens the settings from the menu', async () => {
    const { user } = await renderScreen(<AccountMenu account={account} />);
    await user.click(screen.getByRole('button', { name: /Menu da conta/ }));
    await user.click(screen.getByRole('menuitem', { name: 'Configurações' }));
    expect(await screen.findByTestId('navigated')).toHaveTextContent('/settings');
  });

  it('signs out from the menu', async () => {
    const onSignOut = vi.fn(() => Promise.resolve());
    const { user } = await renderScreen(<AccountMenu account={account} onSignOut={onSignOut} />);
    await user.click(screen.getByRole('button', { name: /Menu da conta/ }));
    await user.click(screen.getByRole('menuitem', { name: 'Sair' }));
    expect(onSignOut).toHaveBeenCalledOnce();
  });

  it('shows only the avatar when compact', async () => {
    await renderScreen(<AccountMenu account={account} compact />);
    expect(screen.queryByText('Victor')).not.toBeInTheDocument();
  });
});
