// Só para as rotas de desenvolvimento: no produto, o texto vem do pacote de conteúdo.
export const MATH_PREVIEW_SAMPLES = {
  with: [
    'Três quartos se escreve $\\frac{3}{4}$ e vale 0,75.',
    '$$\n15 \\div 2{,}5 = \\frac{150}{25} = 6\n$$',
    '$$\n\\frac{1}{1} + \\frac{1}{2} + \\frac{1}{3} + \\frac{1}{4} + \\frac{1}{5} + \\frac{1}{6} + \\frac{1}{7} + \\frac{1}{8} + \\frac{1}{9} = \\frac{7129}{2520}\n$$',
  ].join('\n\n'),
  without: 'Um parágrafo sem nenhuma fórmula.\n\nOutro parágrafo, só com texto.',
  invalid: 'Uma fórmula escrita errado:\n\n$$\n\\frac{1}\n$$',
} as const;
