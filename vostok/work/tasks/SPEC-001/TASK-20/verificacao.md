### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app src/features/question src/features/review --reporter=verbose 2>&1 | grep -E '✓|×' | grep -vE 'review-(tabs|home)\.test' | sed -E 's/ [0-9]+ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
# evidência: mistake-log-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/mistake-log --reporter=verbose
# evidência: review-tabs-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/review --reporter=verbose
# evidência: review-tabs-e2e.txt
pnpm --filter @synestia/web exec playwright test e2e/review-tabs.print.spec.ts -g navegacao-revisar-caderno
pnpm --filter @synestia/web exec vitest run src/app src/features/question
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web lint
```

### Evidências

- `mistake-log-tests.txt` (automática, da verificação)
  - Título: Caderno de erros nos testes
  - Prova: as entradas agrupadas por motivo e tópico, as superadas à parte e o "Refazer agora" começando pela dica do motivo (RF-47, RF-48, CT-27).
  - Trecho: as linhas `✓` de `groups open entries by reason in the fixed order`, `groups each reason by topic and sorts by return day`, `groups two mistakes by reason as in CT-27`, `starts Refazer agora at hint 2 for which operation` e `shows the overcome entries collapsed`, sem nenhum `×`.
  - Falha: uma linha com `×`, `FAIL` ou violação do axe.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/src/features/mistake-log/group-mistakes.ts`
- `review-tabs-tests.txt` (automática, da verificação)
  - Título: Abas da área Revisar nos testes
  - Prova: as abas "Cartões do dia" e "Caderno de erros" levam a `/review` e a `/mistake-log` e marcam só a atual, a aba "Cartões do dia" mostra os cartões e abre a revisão, e a revisão da TASK-21 continua passando com a consulta compartilhada (RF-47).
  - Trecho: as linhas `✓` de `links Cartões do dia to /review and Caderno de erros to /mistake-log`, `marks only the current tab with aria-current`, `starts the review session from the cards tab` e as da `ReviewSession`, sem nenhum `×`.
  - Falha: uma linha com `×`, `FAIL` ou violação do axe.
  - Requer: `apps/web/src/features/review/review-tabs.tsx`, `apps/web/src/features/review/review-home.tsx`
- `review-tabs-e2e.txt` (automática, da verificação)
  - Título: Caderno aberto pela navegação da área Revisar
  - Prova: no navegador, o destino "Revisar" abre os "Cartões do dia", a aba "Caderno de erros" abre o caderno e volta, e "Começar a revisão" abre a sessão, sem violação do axe (RF-47).
  - Trecho: `✓` e `navegacao-revisar-caderno`, e `1 passed`.
  - Falha: `✘`, `failed` ou `Timeout` esperando a URL `/mistake-log`.
  - Requer: `apps/web/e2e/review-tabs.print.spec.ts`, `apps/web/src/features/review/review-tabs.tsx`
- `caderno-agrupado-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Caderno agrupado por motivo e tópico
  - Prova: as entradas abertas agrupadas por motivo, na ordem fixa, e por tópico, com a contagem, a dica de partida e quando cada uma volta (RF-47, CT-27).
  - Trecho: as abas "Cartões do dia" e "Caderno de erros", com a segunda marcada, e os títulos "Não entendi o enunciado" (2), "Não sabia qual conta fazer", "Errei a conta", "Chutei" e "Precisou da resolução", com "Ao refazer, começa pela dica N."
  - Falha: entradas soltas sem grupo, ordem diferente ou contagens erradas.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `caderno-agrupado-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Caderno no celular, tema escuro
  - Prova: o caderno legível a 360 px no tema escuro, sem rolagem horizontal (RF-47).
  - Trecho: os cartões em coluna, com o tópico, "Volta amanhã" e "Refazer agora" visíveis.
  - Falha: texto cortado na lateral ou sem contraste.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `caderno-superados-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Superados à mostra
  - Prova: as entradas já superadas aparecem num bloco próprio, para o progresso ficar visível (RF-47).
  - Trecho: o bloco aberto "Já superados (3)" com três enunciados.
  - Falha: o bloco ausente ou superados misturados aos abertos.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `caderno-vazio-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Caderno vazio com explicação
  - Prova: sem entradas, a tela explica o caderno e oferece o próximo passo (persona, RF-68).
  - Trecho: "O caderno está vazio", a explicação da volta em 1, 3 e 7 dias e "Ir para Estudar".
  - Falha: área vazia sem texto explicativo.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `caderno-carregando-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Caderno carregando
  - Prova: enquanto o caderno carrega, aparece o `Skeleton` (persona, RF-68).
  - Trecho: os blocos do `Skeleton` sob o título "Caderno de erros".
  - Falha: tela em branco.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `caderno-erro-servidor-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Caderno com erro do servidor
  - Prova: uma falha da API mostra o estado de erro com "Tentar de novo" (persona, RF-68).
  - Trecho: o `ErrorState` com o botão "Tentar de novo".
  - Falha: tela em branco ou mensagem técnica.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `caderno-refazer-dica-2-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mistake-log.print.spec.ts`
  - Título: Refazer agora começa pela dica do motivo
  - Prova: "Refazer agora" de uma entrada "não sabia qual conta" abre a questão em modo foco começando pela dica 2 (RF-48, CT-27, RN-07).
  - Trecho: a questão em modo foco com o único botão de dica "2 · Qual conta resolve".
  - Falha: o botão "1 · O que a questão pede" oferecido primeiro, ou a questão fora do modo foco.
  - Requer: `apps/web/src/features/mistake-log/mistake-log-page.tsx`, `apps/web/e2e/mistake-log.print.spec.ts`, `apps/web/e2e/fixtures/mistake-log/`
- `revisar-abas-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/review-tabs.print.spec.ts -g revisar-abas-360-claro`
  - Título: Área Revisar com as abas no celular
  - Prova: a área Revisar mostra as abas "Cartões do dia" e "Caderno de erros", como no protótipo, com a contagem de cartões e "Começar a revisão", sem rolagem horizontal (RF-47).
  - Trecho: a faixa de abas sob "Revisão de hoje", com "Cartões do dia" marcada, "5 cartões para hoje" e o botão "Começar a revisão".
  - Falha: abas ausentes, as duas marcadas, aba cortada na lateral ou a tela "Esta área chega em breve".
  - Requer: `apps/web/src/features/review/review-home.tsx`, `apps/web/src/features/review/review-tabs.tsx`, `apps/web/e2e/review-tabs.print.spec.ts`
