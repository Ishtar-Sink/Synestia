import { render } from '@testing-library/react';
import { createElement } from 'react';
import { Prose } from '@ishtar-sink/vega/prose';
import remarkMath from 'remark-math';
import { remarkMathClassNames } from './remark-math-class-names';

describe('remarkMathClassNames', () => {
  function renderMath(markdown: string) {
    return render(
      createElement(Prose, { markdown, remarkPlugins: [remarkMath, remarkMathClassNames] }),
    );
  }

  it('marks inline math with language-math-inline', () => {
    const { container } = renderMath('$a$');
    expect(container.querySelector('code.language-math-inline')).not.toBeNull();
  });

  it('marks display math with language-math-display', () => {
    const { container } = renderMath('$$\nb\n$$');
    expect(container.querySelector('pre > code.language-math-display')).not.toBeNull();
  });

  it('keeps the classes after the Vega sanitize schema', () => {
    const { container } = renderMath('$a$ e\n\n$$\nb\n$$');
    expect(container.querySelectorAll('code.language-math-inline')).toHaveLength(1);
    expect(container.querySelectorAll('code.language-math-display')).toHaveLength(1);
  });
});
