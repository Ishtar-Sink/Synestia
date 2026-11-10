### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ ?ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web exec eslint src/app src/i18n`

### Verificação

```bash
# evidência: review-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/review --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec eslint src/features/review src/app src/i18n e2e/review.print.spec.ts
```

### Evidências

- `review-tests.txt` (automática, da verificação)
  - Título: Testes da revisão de cartões passam
  - Prova: a prévia do `ts-fsrs` com relógio fixo, partindo do `last_reviewed_at` do servidor, o limite da data-alvo, as quatro notas, o envio da nota, o resumo e os estados da tela passam, sem violação de acessibilidade (RF-49, RF-50, RF-52, CT-28, CT-29).
  - Trecho: as linhas `✓ shows the four ts-fsrs intervals with a fixed clock`, `✓ marks before the exam when the limit applies 5 days ahead`, `✓ uses last_reviewed_at as the last review of the card`, `✓ sends the rating with the injected clock time` e `✓ ends with the summary of cards, time and next review`, e `Tests` sem `failed`.
  - Falha: uma linha com `×` ou `FAIL`.
  - Requer: `apps/web/src/features/review/review-session.tsx`, `apps/web/src/features/review/scheduling/review-scheduler.ts`
- `revisao-notas-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review.print.spec.ts -g revisao-notas-360-claro`
  - Título: Cartão revelado com as quatro notas a 360 px
  - Prova: o verso aparece com as quatro notas e o intervalo em cada uma, "Lembrei" em destaque e "antes da prova" no cartão perto da prova, sem rolagem horizontal (RF-49, RF-50, CT-29).
  - Trecho: os botões "Não lembrei", "Difícil", "Lembrei" e "Fácil", cada um com o intervalo, e um deles com "antes da prova".
  - Falha: botões sem intervalo, cortados ou com rolagem lateral, ou violação do axe no log.
  - Requer: `apps/web/src/features/review/review-session.tsx`, `apps/web/e2e/review.print.spec.ts`
- `revisao-notas-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review.print.spec.ts -g revisao-notas-1280-escuro`
  - Título: Cartão revelado a 1280 px no tema escuro
  - Prova: no computador e no tema escuro, as quatro notas ficam numa linha, legíveis, com os tokens da Vega (RF-49).
  - Trecho: a grade de quatro colunas e o texto com contraste sobre o fundo escuro.
  - Falha: cor clara sobre fundo claro, texto ilegível ou grade quebrada.
  - Requer: `apps/web/src/features/review/review-session.tsx`, `apps/web/e2e/review.print.spec.ts`
- `revisao-resumo-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review.print.spec.ts -g revisao-resumo-360-claro`
  - Título: Resumo calmo no fim da revisão
  - Prova: depois do último cartão aparece o resumo com os cartões, o tempo e a data da próxima revisão (RF-52, CT-28).
  - Trecho: "Revisão feita", "5 cartões", os minutos e a contagem de cada nota.
  - Falha: a tela volta ao primeiro cartão ou o resumo não mostra a próxima revisão.
  - Requer: `apps/web/src/features/review/review-summary.tsx`, `apps/web/e2e/review.print.spec.ts`
- `revisao-vazio-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review.print.spec.ts -g revisao-vazio-360-claro`
  - Título: Revisão sem cartões para hoje
  - Prova: sem cartões devidos, a tela explica o estado e leva de volta a Hoje ([project/frontend-12]).
  - Trecho: "Nenhum cartão para hoje" e o botão "Voltar para Hoje".
  - Falha: tela em branco ou um cartão vazio.
  - Requer: `apps/web/src/features/review/review-session.tsx`, `apps/web/e2e/review.print.spec.ts`
- `revisao-carregando-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review.print.spec.ts -g revisao-carregando-360-escuro`
  - Título: Revisão carregando com skeleton
  - Prova: enquanto os cartões chegam, a tela mostra o skeleton ([project/frontend-04]).
  - Trecho: os blocos do `Skeleton` no lugar do cartão.
  - Falha: tela em branco ou texto "carregando" solto.
  - Requer: `apps/web/src/features/review/review-session.tsx`, `apps/web/e2e/review.print.spec.ts`
- `revisao-erro-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review.print.spec.ts -g revisao-erro-1280-claro`
  - Título: Revisão com erro e tentar de novo
  - Prova: uma falha da API mostra o `ErrorState` com a ação de tentar de novo, sem linguagem de culpa ([project/frontend-12]).
  - Trecho: o título do erro e o botão "Tentar de novo".
  - Falha: tela em branco, erro técnico cru ou ausência do botão.
  - Requer: `apps/web/src/features/review/review-session.tsx`, `apps/web/e2e/review.print.spec.ts`
