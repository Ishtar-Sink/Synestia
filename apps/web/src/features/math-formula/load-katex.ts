type KatexModule = typeof import('katex').default;

let katexPromise: Promise<KatexModule> | undefined;

/** Carrega o KaTeX e o CSS dele só na primeira fórmula (RF-38). */
export function loadKatex(): Promise<KatexModule> {
  katexPromise ??= Promise.all([import('katex'), import('katex/dist/katex.min.css')]).then(
    ([module]) => module.default,
  );
  return katexPromise;
}

export function resetKatexForTests() {
  katexPromise = undefined;
}
