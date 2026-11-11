import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { loadKatex } from './load-katex';
import styles from './math-formula.module.css';

interface MathFormulaProps {
  tex: string;
  display?: boolean;
}

function TexSource({ tex, busy = false }: { tex: string; busy?: boolean }) {
  return (
    <code className={styles.source} aria-busy={busy || undefined}>
      {tex}
    </code>
  );
}

type KatexModule = Awaited<ReturnType<typeof loadKatex>>;
type LoadState =
  { status: 'loading' } | { status: 'failed' } | { status: 'ready'; katex: KatexModule };

function useKatex(): LoadState {
  const [state, setState] = useState<LoadState>({ status: 'loading' });

  useEffect(() => {
    let active = true;
    loadKatex().then(
      (katex) => {
        if (active) setState({ status: 'ready', katex });
      },
      () => {
        // Se o chunk do KaTeX não carrega, o TeX segue legível em vez de derrubar a tela.
        if (active) setState({ status: 'failed' });
      },
    );
    return () => {
      active = false;
    };
  }, []);

  return state;
}

function RenderedFormula({
  katex,
  tex,
  display,
}: Required<MathFormulaProps> & { katex: KatexModule }) {
  const blockRef = useRef<HTMLDivElement>(null);
  const inlineRef = useRef<HTMLSpanElement>(null);

  // O `katex.render` monta o DOM e aplica os estilos pelo CSSOM, o que mantém a CSP sem `style` inline.
  useLayoutEffect(() => {
    const target = display ? blockRef.current : inlineRef.current;
    if (!target) return;
    katex.render(tex, target, {
      displayMode: display,
      output: 'htmlAndMathml',
      throwOnError: false,
      errorColor: 'var(--text-muted)',
      strict: 'ignore',
      trust: false,
      maxSize: 10,
      maxExpand: 1000,
    });
  }, [katex, tex, display]);

  if (!display) return <span ref={inlineRef} />;
  // Quem usa teclado precisa alcançar a rolagem horizontal de uma fórmula larga.
  // eslint-disable-next-line jsx-a11y/no-noninteractive-tabindex
  return <div className={styles.display} ref={blockRef} tabIndex={0} />;
}

/** Fórmula em HTML e MathML, em linha ou em bloco (RF-38). */
export function MathFormula({ tex, display = false }: MathFormulaProps) {
  const state = useKatex();
  if (state.status === 'ready')
    return <RenderedFormula katex={state.katex} tex={tex} display={display} />;
  return <TexSource tex={tex} busy={state.status === 'loading'} />;
}
