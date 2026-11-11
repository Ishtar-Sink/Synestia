### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '^\s*(✓|×)' | sed -E 's/ [0-9.]+m?s$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
pnpm install
pnpm --filter @synestia/web lint
pnpm --filter @synestia/web typecheck
# evidência: math-formula-unit.txt
pnpm --filter @synestia/web exec vitest run src/features/math-formula --reporter=verbose
# evidência: math-formula-e2e.txt
pnpm --filter @synestia/web exec playwright test e2e/math-formula.spec.ts
# evidência: entry-without-katex.txt
pnpm --filter @synestia/web build && pnpm --filter @synestia/web exec node scripts/check-entry-budget.mjs --forbid-text 'KaTeX parse error'
```

### Evidências

- `math-formula-unit.txt` (automática, da verificação)
  - Título: Testes do MathFormula e do MathProse
  - Prova: a fórmula sai em HTML e MathML, em linha e em bloco, o TeX aparece enquanto o KaTeX carrega e quando ele falha, e o Markdown sem fórmula não carrega o KaTeX (RF-38, CT-23).
  - Trecho: as linhas `✓` de `renders an inline formula with MathML`, `shows the TeX source while KaTeX loads`, `does not load KaTeX without math` e `keeps the classes after the Vega sanitize schema`, e `Tests` sem `failed`.
  - Falha: uma linha `×`, ou `does not load KaTeX without math` falhando com chamadas ao `loadKatex`.
- `math-formula-e2e.txt` (automática, da verificação)
  - Título: KaTeX só na tela com fórmula, no navegador
  - Prova: no Chromium, a tela sem fórmula não pede nenhum arquivo do KaTeX, a tela com fórmula pede, e a fórmula tem MathML (CT-23, RF-38).
  - Trecho: as linhas `✓` de `loads KaTeX only on the screen with a formula` e `renders MathML for screen readers`, e `passed` sem `failed`.
  - Falha: `✘` com a lista de URLs do KaTeX não vazia na tela sem fórmula.
- `entry-without-katex.txt` (automática, da verificação)
  - Título: KaTeX fora do pacote da primeira tela
  - Prova: o build de produção fica no orçamento de 170 KB e nenhum chunk da primeira tela contém o KaTeX (RF-38, RNF-03, CA-11).
  - Trecho: `budget: ok` e `forbidden text absent: KaTeX parse error`.
  - Falha: `forbidden text found in ...` ou `budget: exceeded`.
- `formula-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/math-formula.print.spec.ts -g formula-360-claro`
  - Requer: `apps/web/src/features/math-formula/math-prose.tsx`, `apps/web/e2e/math-formula.print.spec.ts`
  - Título: Fórmulas a 360 px no tema claro
  - Prova: a fração em linha e as fórmulas em bloco renderizam no texto de leitura, e a fórmula longa rola dentro do bloco sem alargar a página (RF-38).
  - Trecho: ¾ em linha no parágrafo, "15 ÷ 2,5 = 150/25 = 6" centralizada e a soma longa cortada na borda do bloco.
  - Falha: o TeX cru (`\frac`) no lugar da fórmula, rolagem horizontal da página ou violação de axe.
- `formula-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/math-formula.print.spec.ts -g formula-1280-escuro`
  - Requer: `apps/web/src/features/math-formula/math-prose.tsx`, `apps/web/e2e/math-formula.print.spec.ts`
  - Título: Fórmulas a 1280 px no tema escuro
  - Prova: as fórmulas usam a cor do texto do tema e ficam legíveis no escuro (RF-38, [project/frontend-07]).
  - Trecho: as fórmulas em cor clara sobre o fundo escuro, a soma longa inteira.
  - Falha: fórmula preta sobre fundo escuro ou violação de contraste no axe.
- `formula-invalida-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/math-formula.print.spec.ts -g formula-invalida-360-escuro`
  - Requer: `apps/web/src/features/math-formula/math-formula.tsx`, `apps/web/e2e/math-formula.print.spec.ts`
  - Título: TeX inválido sem quebrar a tela
  - Prova: uma fórmula escrita errado no pacote aparece como texto em tom neutro, sem derrubar a lição nem usar `danger` (RN-14).
  - Trecho: o `\frac{1}` em cinza, com o resto da tela normal.
  - Falha: tela em branco, erro no console derrubando a rota ou o texto em vermelho.
