### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ ?ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web exec eslint src/app src/i18n`

### Verificação

```bash
# evidência: today-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/today --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec eslint src/features/today src/app src/i18n e2e/today.print.spec.ts
```

### Evidências

- `today-tests.txt` (automática, da verificação)
  - Título: Testes da tela Hoje passam
  - Prova: a contagem no fuso do usuário, a missão com tempo, a troca, a versão curta, a retomada e os estados passam, sem violação de acessibilidade (RF-21 a RF-26, CT-08, CT-14, CT-15).
  - Trecho: as linhas `✓ updates the countdown when the date changes`, `✓ hides the countdown without a target date`, `✓ swaps an item for another of the same kind`, `✓ switches to the short mission and back` e `✓ shows the lesson in progress with its step`, e `Tests` sem `failed`.
  - Falha: uma linha com `×` ou `FAIL`.
  - Requer: `apps/web/src/features/today/today-screen.tsx`
- `hoje-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-360-claro`
  - Título: Hoje com contagem, missão e retomada a 360 px
  - Prova: a contagem até a prova, a missão com o tempo de cada item e o total, o botão "Trocar" e "continuar de onde parou" cabem no celular, sem rolagem horizontal (RF-21, RF-22, RF-23, RF-25, RF-26, CT-15).
  - Trecho: "Faltam 26 dias", "cerca de 31 min", o botão "Trocar" e "passo 4 de 7".
  - Falha: contagem ausente, itens sem tempo, botão cortado ou rolagem lateral.
  - Requer: `apps/web/src/features/today/today-screen.tsx`, `apps/web/e2e/today.print.spec.ts`
- `hoje-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-1280-escuro`
  - Título: Hoje a 1280 px no tema escuro
  - Prova: no computador e no tema escuro, a tela mantém a hierarquia (contagem, missão, retomada) com contraste (RF-21, RF-22).
  - Trecho: o número grande da contagem e a missão legíveis sobre o fundo escuro.
  - Falha: texto sem contraste ou layout esticado sem largura máxima.
  - Requer: `apps/web/src/features/today/today-screen.tsx`, `apps/web/e2e/today.print.spec.ts`
- `hoje-curta-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-curta-360-claro`
  - Título: Missão curta de cerca de 10 minutos
  - Prova: a versão curta troca a lista e o total, com o caminho de volta para a completa (RF-24, CT-15).
  - Trecho: "cerca de 10 min" e "Voltar para a missão completa".
  - Falha: a lista não muda ou o total continua em 31 min.
  - Requer: `apps/web/src/features/today/daily-mission.tsx`, `apps/web/e2e/today.print.spec.ts`
- `hoje-sem-data-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-sem-data-360-escuro`
  - Título: Hoje sem data-alvo esconde a contagem
  - Prova: sem data-alvo, a contagem some e a missão continua (RF-21, CT-08, FA-01).
  - Trecho: "Bom te ver por aqui" sem número de dias, e a missão logo abaixo.
  - Falha: "Faltam 0 dias", "Já passou" ou a contagem vazia visível.
  - Requer: `apps/web/src/features/today/target-countdown.tsx`, `apps/web/e2e/today.print.spec.ts`
- `hoje-vazio-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-vazio-360-claro`
  - Título: Hoje sem itens na missão
  - Prova: sem conteúdo, a tela explica o que fazer e oferece o caminho ([project/frontend-12]).
  - Trecho: "Nada para hoje ainda" e o botão "Ir para Estudar".
  - Falha: uma missão vazia com "cerca de 0 min".
  - Requer: `apps/web/src/features/today/today-screen.tsx`, `apps/web/e2e/today.print.spec.ts`
- `hoje-carregando-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-carregando-360-claro`
  - Título: Hoje carregando com skeleton
  - Prova: enquanto a missão chega, a tela mostra o skeleton ([project/frontend-04]).
  - Trecho: os blocos do `Skeleton` no lugar da contagem e da missão.
  - Falha: tela em branco.
  - Requer: `apps/web/src/features/today/today-screen.tsx`, `apps/web/e2e/today.print.spec.ts`
- `hoje-erro-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/today.print.spec.ts -g hoje-erro-1280-claro`
  - Título: Hoje com erro e tentar de novo
  - Prova: uma falha da API mostra o `ErrorState` com a ação de tentar de novo ([project/frontend-12]).
  - Trecho: o título do erro e o botão "Tentar de novo".
  - Falha: tela em branco ou erro técnico cru.
  - Requer: `apps/web/src/features/today/today-screen.tsx`, `apps/web/e2e/today.print.spec.ts`
