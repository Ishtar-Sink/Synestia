import { screen } from '@testing-library/react';
import { FooterCredits } from './footer-credits';
import { renderScreen } from '../test/render-screen';

describe('FooterCredits', () => {
  it('links to the source code of the running version', async () => {
    await renderScreen(<FooterCredits />);
    expect(screen.getByRole('link', { name: 'Código-fonte desta versão' })).toHaveAttribute(
      'href',
      `${__SYNESTIA_SOURCE_URL__}/tree/v${__SYNESTIA_VERSION__}`,
    );
  });

  it('shows the made with Synestia credit', async () => {
    await renderScreen(<FooterCredits />);
    expect(screen.getByText('Feito com Synestia · AGPL-3.0')).toBeInTheDocument();
  });
});
