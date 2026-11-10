### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app src/features/column-arithmetic src/features/math-formula --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
# evidência: lesson-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/lesson --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app src/features/column-arithmetic src/features/math-formula
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web lint
```

### Evidências

- `lesson-tests.txt` (automática, da verificação)
  - Título: Lição em passos nos testes
  - Prova: os 8 tipos de bloco renderizam, a pergunta intermediária libera o passo só depois da resposta, o erro mostra o porquê com "ver de novo" e "seguir", o resumo dos passos e a retomada no passo salvo (RF-20, RF-29 a RF-32, CT-14, CT-17, CT-18).
  - Trecho: as linhas `✓` de `goes through all 8 block types and finishes`, `only shows the next step after the check question is answered`, `offers see again and move on after a wrong answer`, `resumes at the saved step with the previous steps summarized` e `saves the progress on every step`, sem nenhum `×`.
  - Falha: uma linha com `×`, `FAIL` ou violação do axe.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/src/features/lesson/lesson-step.tsx`
- `licao-cotidiano-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Exemplo do cotidiano no celular
  - Prova: o bloco de exemplo do cotidiano em `accentSoft` a 360 px (RF-29, CT-17).
  - Trecho: o aviso "No dia a dia" com a conta de R$ 287 e o botão "Continuar" fixo embaixo.
  - Falha: bloco sem fundo de destaque ou ação fora da tela.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-conta-armada-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Conta armada dentro da lição
  - Prova: o bloco `column_arithmetic` mostra a divisão na chave com o algarismo ativo e a tabuada aberta (RF-29, CT-17).
  - Trecho: a chave 287 | 11, uma célula destacada e a tabuada do 11.
  - Falha: grade ausente ou desalinhada.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-pergunta-erro-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Pergunta intermediária errada mostra o porquê
  - Prova: o erro mostra o porquê em tom neutro e oferece "Ver de novo este passo" e "Seguir" (RF-30, RF-31, CT-18).
  - Trecho: o aviso "Ainda não. Olha o porquê:", "certa" em verde, "sua" em cinza e os dois botões.
  - Falha: vermelho de erro, ou só um botão.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-armadilha-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Armadilha no tema escuro
  - Prova: o bloco `pitfall` em `warningSoft`, legível no escuro a 360 px (RF-29, CT-17).
  - Trecho: o aviso "Atenção: o que sobra precisa ser menor que o divisor".
  - Falha: aviso sem contraste ou sem ícone.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-formula-resumo-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Fórmula com os passos feitos acima
  - Prova: a fórmula renderizada e os passos anteriores em resumo acima do atual (RF-29, RF-32, CT-17).
  - Trecho: a lista "Passos anteriores" com seis itens marcados e a fórmula 11 × 26 + 1 = 287.
  - Falha: resumo ausente ou fórmula como texto LaTeX cru.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-tabela-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Tabela rolando sem quebrar a página
  - Prova: o bloco `media` com tabela rola só dentro da figura, com legenda (RF-29, CT-17).
  - Trecho: a tabela cortada à direita dentro da figura e a legenda abaixo, sem rolagem da página.
  - Falha: a página inteira mais larga que a tela.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-agora-voce-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Agora você com os primeiros passos feitos
  - Prova: o bloco `your_turn` mostra os passos dados e a pergunta que falta (RF-29, CT-17).
  - Trecho: o selo "Agora você", os dois passos marcados e as alternativas.
  - Falha: sem os passos dados ou sem o selo.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-retomada-360.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Lição retomada no passo salvo
  - Prova: abrir a lição com progresso salvo no passo 4 leva direto a ele (RF-20, CT-14).
  - Trecho: "4/9" no cabeçalho e três resumos acima do passo atual.
  - Falha: a lição recomeçando em "1/9".
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-carregando-1280.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Lição carregando
  - Prova: enquanto a lição carrega, aparece o `Skeleton` no modo foco (persona, RF-68).
  - Trecho: os blocos do `Skeleton` sob o cabeçalho.
  - Falha: tela em branco.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
- `licao-erro-servidor-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts`
  - Título: Lição com erro do servidor
  - Prova: uma falha da API mostra o estado de erro com "Tentar de novo" (persona, RF-68).
  - Trecho: o `ErrorState` com o botão "Tentar de novo".
  - Falha: tela em branco ou mensagem técnica.
  - Requer: `apps/web/src/features/lesson/lesson-page.tsx`, `apps/web/e2e/lesson.print.spec.ts`, `apps/web/e2e/fixtures/lesson/`
