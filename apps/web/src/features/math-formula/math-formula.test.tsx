import { render, screen, waitFor } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { MathFormula } from './math-formula';
import { loadKatex, resetKatexForTests } from './load-katex';

vi.mock('./load-katex', async (importOriginal) => {
  const original = await importOriginal<typeof import('./load-katex')>();
  return { ...original, loadKatex: vi.fn(original.loadKatex) };
});

const realLoadKatex = vi.mocked(loadKatex).getMockImplementation();

describe('MathFormula', () => {
  beforeEach(() => {
    resetKatexForTests();
    vi.mocked(loadKatex).mockImplementation(realLoadKatex ?? loadKatex);
  });

  it('renders an inline formula with MathML', async () => {
    const { container } = render(<MathFormula tex="\frac{3}{4}" />);
    await waitFor(() => {
      expect(container.querySelector('math')).not.toBeNull();
    });
    expect(container.querySelector('.katex-html')).toHaveAttribute('aria-hidden', 'true');
  });

  it('renders a display formula as a block', async () => {
    const { container } = render(<MathFormula tex="15 \div 2{,}5" display />);
    await waitFor(() => {
      expect(container.querySelector('.katex-display')).not.toBeNull();
    });
  });

  it('shows the TeX source while KaTeX loads', () => {
    vi.mocked(loadKatex).mockImplementation(() => new Promise(() => undefined));
    render(<MathFormula tex="\frac{3}{4}" />);
    const source = screen.getByText('\\frac{3}{4}');
    expect(source).toHaveAttribute('aria-busy', 'true');
  });

  it('shows the TeX source when KaTeX fails to load', async () => {
    const failure = Promise.reject(new Error('chunk'));
    failure.catch(() => undefined);
    vi.mocked(loadKatex).mockImplementation(() => failure);
    render(<MathFormula tex="\frac{3}{4}" />);
    const source = await screen.findByText('\\frac{3}{4}');
    expect(source).not.toHaveAttribute('aria-busy');
  });

  it('renders invalid TeX without throwing', async () => {
    const { container } = render(<MathFormula tex="\frac{1}" />);
    await waitFor(() => {
      expect(container.querySelector('.katex-error')).not.toBeNull();
    });
  });

  it('has no axe violations', async () => {
    const { container } = render(<MathFormula tex="\frac{3}{4}" />);
    await waitFor(() => {
      expect(container.querySelector('math')).not.toBeNull();
    });
    expect(await axe(container)).toHaveNoViolations();
  });
});
