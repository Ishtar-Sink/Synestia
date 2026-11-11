import { render, waitFor } from '@testing-library/react';
import { axe } from 'vitest-axe';
import { loadKatex } from './load-katex';
import { MathProse } from './math-prose';

vi.mock('./load-katex', async (importOriginal) => {
  const original = await importOriginal<typeof import('./load-katex')>();
  return { ...original, loadKatex: vi.fn(original.loadKatex) };
});

describe('MathProse', () => {
  beforeEach(() => {
    vi.mocked(loadKatex).mockClear();
  });

  it('renders inline and display math inside Prose', async () => {
    const { container } = render(
      <MathProse markdown={'Fração $\\frac{3}{4}$\n\n$$\n15 \\div 2{,}5 = 6\n$$'} />,
    );
    await waitFor(() => {
      expect(container.querySelectorAll('math')).toHaveLength(2);
    });
    expect(container.querySelectorAll('.katex-display math')).toHaveLength(1);
  });

  it('keeps regular code blocks as code', () => {
    const { container } = render(<MathProse markdown={'```js\nconst a = 1;\n```'} />);
    expect(container.querySelector('pre > code.language-js')).not.toBeNull();
  });

  it('does not load KaTeX without math', () => {
    render(<MathProse markdown={'Um parágrafo.\n\nOutro parágrafo com `código`.'} />);
    expect(loadKatex).not.toHaveBeenCalled();
  });

  it('has no axe violations', async () => {
    const { container } = render(<MathProse markdown="Fração $\frac{3}{4}$" />);
    await waitFor(() => {
      expect(container.querySelector('math')).not.toBeNull();
    });
    expect(await axe(container)).toHaveNoViolations();
  });
});
