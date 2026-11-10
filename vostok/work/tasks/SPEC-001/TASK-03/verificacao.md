### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ ?ms$//' | sort`
- `pnpm --filter @synestia/web exec tsc --noEmit -p tsconfig.json`
- `pnpm --filter @synestia/web exec eslint --max-warnings 0 src/i18n`

### Verificação

```bash
# evidência: motor-divisao.txt
pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/engine/plan-division.test.ts --reporter=verbose
# evidência: motor-outras-operacoes.txt
pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/engine/plan-multiplication.test.ts src/features/column-arithmetic/engine/plan-addition.test.ts src/features/column-arithmetic/engine/plan-subtraction.test.ts --reporter=verbose
# evidência: motor-entrada-e-textos.txt
pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/engine/plan-steps.test.ts src/features/column-arithmetic/engine/decimal-operand.test.ts --reporter=verbose
pnpm --filter @synestia/web exec eslint --max-warnings 0 src/features/column-arithmetic/engine src/i18n
pnpm --filter @synestia/web exec tsc --noEmit -p tsconfig.json
pnpm --filter @synestia/web exec vitest run src/app
```

Resultado esperado: os três `vitest run` do motor com todos os testes listados nos passos 2, 6, 9, 12, 14 e 17 marcados como aprovados; ESLint e `tsc` sem nenhuma mensagem; os testes de `src/app` iguais ao baseline.

### Evidências

- `motor-divisao.txt` (automática, da verificação)
  - Título: Divisão na chave acerta os casos da referência
  - Prova: o motor calcula os passos de 287 ÷ 11 (26, resto 1), 208 ÷ 2 (104), 15 ÷ 2,5 (6), 15 ÷ 2 (7,5) e 10 ÷ 3 (3,33 com aviso), seguindo as 4 perguntas da divisão (RF-33, CT-19, CB-06, CB-07, CB-08, CB-10).
  - Trecho: as linhas `✓` de `287 ÷ 11 follows the four questions and gives 26 remainder 1`, `208 ÷ 2 writes the intermediate zero and gives 104`, `15 ÷ 2,5 equalizes the decimal places and solves 150 ÷ 25 = 6`, `15 ÷ 2 places the comma and appends a zero to give 7,5` e `10 ÷ 3 stops at 2 decimal places with 3,33 and warns`, e `Tests  8 passed`.
  - Falha: uma linha `×` com o valor esperado e o recebido (ex.: `expected '14' to be '104'`), ou `Failed to load` do módulo.
  - Requer: `apps/web/src/features/column-arithmetic/engine/plan-division.ts`, `apps/web/src/features/column-arithmetic/engine/plan-division.test.ts`
- `motor-outras-operacoes.txt` (automática, da verificação)
  - Título: Multiplicação, soma e subtração em colunas
  - Prova: o motor calcula os passos em colunas de 3,5 × 2,5 (8,75), 1.036 + 287 (1.323) e 1.000 − 287 (713), com "vai um", empréstimo através de zeros e vírgula (RF-34, CT-20).
  - Trecho: as linhas `✓` de `3,5 × 2,5 multiplies 35 × 25 and places two decimal places to give 8,75`, `1.036 + 287 adds column by column with carries to give 1.323` e `1.000 − 287 borrows across zeros to give 713`, e `Tests  10 passed`.
  - Falha: uma linha `×` com o valor esperado e o recebido, ou `Failed to load` de um dos módulos.
  - Requer: `apps/web/src/features/column-arithmetic/engine/plan-multiplication.ts`, `apps/web/src/features/column-arithmetic/engine/plan-addition.ts`, `apps/web/src/features/column-arithmetic/engine/plan-subtraction.ts`, `apps/web/src/features/column-arithmetic/engine/plan-multiplication.test.ts`, `apps/web/src/features/column-arithmetic/engine/plan-addition.test.ts`, `apps/web/src/features/column-arithmetic/engine/plan-subtraction.test.ts`
- `motor-entrada-e-textos.txt` (automática, da verificação)
  - Título: Entrada em pt-br, recusas e textos falados
  - Prova: `planSteps` lê números em pt-br, usa 2 casas por padrão, recusa a divisão por zero com um código estável e todo passo tem texto falado em pt-br no namespace `column-arithmetic`, base do texto equivalente da TASK-17 (RF-33, RF-34, CB-10).
  - Trecho: as linhas `✓` de `every spoken_text_key renders in pt-br without missing params`, `rejects division by zero with division_by_zero` e `uses 2 decimal places by default`.
  - Falha: `×` em `every spoken_text_key renders ...` com a chave sem texto, ou `×` nas recusas.
  - Requer: `apps/web/src/features/column-arithmetic/engine/plan-steps.ts`, `apps/web/src/features/column-arithmetic/engine/plan-steps.test.ts`, `apps/web/src/features/column-arithmetic/engine/decimal-operand.ts`, `apps/web/src/features/column-arithmetic/engine/decimal-operand.test.ts`, `apps/web/src/i18n/pt-br/column-arithmetic.json`
