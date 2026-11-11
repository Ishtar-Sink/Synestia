### Concluída quando

- [x] O `MathFormula` renderiza fórmulas com KaTeX em HTML e MathML, em linha e em bloco (RF-38).

  > Como comprovar: em `math-formula-unit.txt`, `renders an inline formula with MathML` e `renders a display formula as a block` passam; nos prints `formula-360-claro.png` e `formula-1280-escuro.png`, as frações aparecem desenhadas, não como `\frac`.

- [x] O KaTeX só é carregado nas telas com fórmula e fica fora do pacote da primeira tela (RF-38, CT-23).

  > Como comprovar: em `math-formula-e2e.txt`, `loads KaTeX only on the screen with a formula` passa; em `entry-without-katex.txt`, aparecem `budget: ok` e `forbidden text absent: KaTeX parse error`.

- [x] O `MathProse` estende o `Prose` da Vega com `$...$` e `$$...$$`, sem afrouxar a sanitização, e mantém os blocos de código comuns.

  > Como comprovar: em `math-formula-unit.txt`, `keeps the classes after the Vega sanitize schema`, `renders inline and display math inside Prose` e `keeps regular code blocks as code` passam.

- [x] Os estados da fórmula estão cobertos: o TeX aparece enquanto o KaTeX carrega e quando ele falha, e um TeX inválido aparece em tom neutro.

  > Como comprovar: em `math-formula-unit.txt`, `shows the TeX source while KaTeX loads`, `shows the TeX source when KaTeX fails to load` e `renders invalid TeX without throwing` passam; o print `formula-invalida-360-escuro.png` mostra o TeX em cinza.

- [x] A 360 px, uma fórmula longa rola dentro do próprio bloco, sem rolagem horizontal da página, e as telas passam no axe nos dois temas.

  > Como comprovar: em `math-formula-e2e.txt`, `scrolls a long formula inside its block at 360 px` passa, e os três prints foram gravados (o spec falha com violação de axe).
