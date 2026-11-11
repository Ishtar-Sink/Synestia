### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app src/features/column-arithmetic/engine --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
# evidência: column-arithmetic-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/components src/features/column-arithmetic/practice --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app src/features/column-arithmetic/engine
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web lint
```

### Evidências

- `column-arithmetic-tests.txt` (automática, da verificação)
  - Título: Conta armada e Treinar contas nos testes
  - Prova: o algarismo ativo e o texto equivalente de cada passo, a tabuada sob demanda e a tela que conduz 15 ÷ 2,5 e explica 5 ÷ 0 (RF-35, RF-36, RF-37, CT-21, CT-22, CB-09).
  - Trecho: as linhas `✓` de `announces each step in a polite live region`, `offers the divisor table only on a division`, `walks through 15 ÷ 2,5 with the engine steps` e `explains division by zero without opening steps`, sem nenhum `×`.
  - Falha: uma linha com `×`, `FAIL` ou `toHaveNoViolations` no resumo.
  - Requer: `apps/web/src/features/column-arithmetic/components/column-arithmetic.tsx`, `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx`
- `treinar-contas-passos-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/column-arithmetic.print.spec.ts`
  - Título: Treinar contas com 15 ÷ 2,5 no celular
  - Prova: a conta digitada vira a divisão na chave, com o algarismo da vez em destaque e a tabuada aberta, a 360 px sem rolagem horizontal (RF-35, RF-36, RF-37, CT-22).
  - Trecho: a chave com o divisor 25 (o 2,5 sem a vírgula, depois de igualar as casas decimais), uma célula destacada em `primarySoft`, "Passo 3 de N" e a lista da tabuada do 25.
  - Falha: grade desalinhada, nenhum algarismo destacado ou a página cortada na lateral.
  - Requer: `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx`, `apps/web/e2e/column-arithmetic.print.spec.ts`
- `treinar-contas-passos-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/column-arithmetic.print.spec.ts`
  - Título: Zero intermediário no computador, tema escuro
  - Prova: 208 ÷ 2 no passo do zero do meio, legível no tema escuro a 1280 px (RF-35).
  - Trecho: o 0 no quociente parcial e o destaque com contraste no fundo escuro.
  - Falha: texto ilegível no escuro ou cores fora dos tokens.
  - Requer: `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx`, `apps/web/e2e/column-arithmetic.print.spec.ts`
- `treinar-contas-divisao-por-zero-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/column-arithmetic.print.spec.ts`
  - Título: Divisão por zero explicada sem abrir passos
  - Prova: 5 ÷ 0 mostra o aviso em tom informativo e nenhuma conta armada (CT-22, CB-09).
  - Trecho: o aviso "Não se divide por zero" e nenhuma grade de algarismos.
  - Falha: passos abertos, tela em branco ou aviso em vermelho.
  - Requer: `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx`, `apps/web/e2e/column-arithmetic.print.spec.ts`
- `treinar-contas-vazio-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/column-arithmetic.print.spec.ts`
  - Título: Treinar contas antes da primeira conta
  - Prova: o estado vazio com texto explicativo a 360 px (persona, estados).
  - Trecho: "Nenhuma conta ainda" e a explicação abaixo do campo.
  - Falha: área vazia sem explicação.
  - Requer: `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx`, `apps/web/e2e/column-arithmetic.print.spec.ts`
- `treinar-contas-carregando-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/column-arithmetic.print.spec.ts`
  - Título: Treinar contas carregando
  - Prova: enquanto a tela carrega, aparece o `Skeleton` da casca, no tema escuro (persona, estados).
  - Trecho: os blocos do `Skeleton` no lugar do conteúdo.
  - Falha: tela em branco durante a carga.
  - Requer: `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx`, `apps/web/e2e/column-arithmetic.print.spec.ts`
