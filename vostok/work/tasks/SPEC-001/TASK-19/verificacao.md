### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app src/features/math-formula --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
# evidência: question-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/question --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app src/features/math-formula
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web lint
```

### Evidências

- `question-tests.txt` (automática, da verificação)
  - Título: Questão, dicas e caderno nos testes
  - Prova: a escada abre em ordem, a dica 3 é a resolução com "por quê?", o retorno depois da resposta, os cinco motivos, fonte, ano, selo de IA, a questão sem dicas e o registro no caderno (RF-39 a RF-45, CT-24, CT-25, CT-26, CB-13, CB-14).
  - Trecho: as linhas `✓` de `opens the hints in order and keeps the opened ones visible`, `shows the right answer as success and the wrong choice as your answer`, `shows only the solution when the question has no hints`, `tells that the solution goes to the mistake log after hint 3 and a right answer` e `records the mistake with question, answer and reason`, sem nenhum `×`.
  - Falha: uma linha com `×`, `FAIL` ou violação do axe.
  - Requer: `apps/web/src/features/question/question-view.tsx`, `apps/web/src/features/question/hint-ladder.tsx`
- `questao-escada-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Escada de dicas no celular
  - Prova: as dicas 1 e 2 abertas e visíveis, e só o botão da 3 oferecido, a 360 px (RF-39, CT-24).
  - Trecho: os dois blocos de dica em `accentSoft` e o botão "3 · Ver a resolução" abaixo.
  - Falha: dica 3 oferecida antes da 2, dica aberta sumindo ou corte lateral.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-resolucao-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Resolução linha por linha com por quê
  - Prova: a dica 3 mostra a resolução em linhas, com o "Por quê?" de uma linha aberto (RF-40, CT-24).
  - Trecho: as quatro linhas numeradas e o texto do porquê sob a primeira.
  - Falha: resolução num parágrafo só ou sem o "Por quê?".
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-erro-motivo-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Depois de errar, onde você travou
  - Prova: a certa em `success`, a escolhida neutra com "sua resposta" e os cinco motivos, sem vermelho (RF-41, RF-42, CT-25, RN-14).
  - Trecho: o selo "resposta certa" em verde, "sua resposta" em cinza e o grupo "Onde você travou?".
  - Falha: alternativa errada em vermelho ou o grupo de motivos ausente.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-motivo-anotado-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Motivo anotado no caderno, tema escuro
  - Prova: o registro do motivo confirma a volta pela dica 2 (RF-45, RN-07).
  - Trecho: o aviso "Anotado no caderno de erros" com "começando pela dica 2".
  - Falha: nenhum aviso depois de escolher o motivo.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-acerto-com-resolucao-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Acerto depois da resolução vai ao caderno
  - Prova: abrir a dica 3 e acertar mostra "precisou da resolução", sem linguagem de falha (CB-14, RN-05).
  - Trecho: o aviso verde com "vai para o caderno como \"precisou da resolução\"".
  - Falha: nenhuma menção ao caderno ou tom de erro.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-sem-dicas-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Questão sem dicas mostra só a resolução
  - Prova: a questão sem dicas não finge a escada (RF-44, CB-13, CT-26).
  - Trecho: nenhum botão numerado de dica e a resolução aberta.
  - Falha: botões "1 ·" ou "2 ·" na tela.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-carregando-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Questão carregando
  - Prova: enquanto a questão carrega, aparece o `Skeleton` no modo foco (persona, RF-68).
  - Trecho: os blocos do `Skeleton` sob o `FocusHeader`.
  - Falha: tela em branco.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
- `questao-erro-servidor-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/question.print.spec.ts`
  - Título: Questão com erro do servidor
  - Prova: uma falha da API mostra o estado de erro com "Tentar de novo" (persona, RF-68).
  - Trecho: o `ErrorState` com o botão "Tentar de novo".
  - Falha: tela em branco ou mensagem técnica.
  - Requer: `apps/web/src/features/question/question-page.tsx`, `apps/web/e2e/question.print.spec.ts`, `apps/web/e2e/fixtures/question/`
