import { Prose } from '@ishtar-sink/vega/prose';
import type { ProseComponents, ProsePlugin, ProseProps } from '@ishtar-sink/vega/prose';
import type { ComponentPropsWithoutRef } from 'react';
import remarkMath from 'remark-math';
import { MathFormula } from './math-formula';
import { remarkMathClassNames } from './remark-math-class-names';

interface HastNode {
  children: Array<{ type: string; properties?: Record<string, unknown> }>;
}
type CodeProps = ComponentPropsWithoutRef<'code'> & { node?: HastNode };
type PreProps = ComponentPropsWithoutRef<'pre'> & { node?: HastNode };

const mathRemarkPlugins: ProsePlugin[] = [remarkMath, remarkMathClassNames];

function MathAwareCode(props: CodeProps) {
  // O `node` do hast não é atributo de DOM, então sai antes de repassar as props.
  const { className, children, ...rest } = props;
  delete rest.node;
  const tex = typeof children === 'string' ? children.replace(/\n$/, '') : '';
  if (className === 'language-math-inline') return <MathFormula tex={tex} />;
  if (className === 'language-math-display') return <MathFormula tex={tex} display />;
  return (
    <code className={className} {...rest}>
      {children}
    </code>
  );
}

function MathAwarePre(props: PreProps) {
  const { node, children, ...rest } = props;
  const child = node?.children[0];
  const isDisplayMath =
    child?.type === 'element' &&
    Array.isArray(child.properties?.className) &&
    child.properties.className.includes('language-math-display');
  return isDisplayMath ? <>{children}</> : <pre {...rest}>{children}</pre>;
}

const mathComponents: ProseComponents = { code: MathAwareCode, pre: MathAwarePre };

/** O `Prose` da Vega com fórmulas em `$...$` e `$$...$$`; o KaTeX só carrega quando há fórmula. */
export function MathProse(props: Omit<ProseProps, 'remarkPlugins' | 'components'>) {
  return <Prose {...props} remarkPlugins={mathRemarkPlugins} components={mathComponents} />;
}
