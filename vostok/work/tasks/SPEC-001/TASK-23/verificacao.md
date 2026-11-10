### Baseline

- `cargo test -p synestia-server --test exams_attempts 2>&1 | grep '^test ' | sort`
- `cargo test -p synestia-server --test content_catalog 2>&1 | grep '^test ' | sort`
- `cargo clippy -p synestia-server --all-targets -- -D warnings`
- `pnpm --filter @synestia/web exec vitest run src/app src/features/question --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ ?ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web exec eslint src/app src/i18n`

### Verificação

```bash
# evidência: mock-exam-list-api.txt
cargo test -p synestia-server --test exams_list
cargo test -p synestia-server --test exams_attempts
cargo clippy -p synestia-server --all-targets -- -D warnings
# evidência: mock-exam-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/mock-exam --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app src/features/question
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec eslint src/features/mock-exam src/app src/i18n e2e/mock-exam.print.spec.ts e2e/mock-exam.timer.spec.ts
```

### Evidências

- `mock-exam-list-api.txt` (automática, da verificação)
  - Título: API lista os simulados importados
  - Prova: a nova rota `GET /api/v1/mock-exams` devolve os simulados do pacote com questões, tempo e pesos por área, só com sessão, base da tela Simulados (RF-53, RN-13).
  - Trecho: as linhas `test lists_the_mock_exams_of_the_package ... ok` e `test mock_exam_list_requires_a_session ... ok`, e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `404` na lista.
  - Requer: `apps/server/src/exams/interface/list_handler.rs`, `apps/server/tests/exams_list.rs`
- `mock-exam-tests.txt` (automática, da verificação)
  - Título: Testes do simulado passam
  - Prova: os dois modos, o cronômetro da Vega com os avisos e a entrega no fim, a grade com três estados, a confirmação, a retomada, o resultado por área e o registro no caderno passam, sem violação de acessibilidade (RF-53 a RF-60, CT-30 a CT-33).
  - Trecho: as linhas `✓ exam mode has a timer and no hints`, `✓ practice mode has hints and no timer`, `✓ announces the 30, 10 and 5 minute warnings`, `✓ confirms the submission with blank and marked counts`, `✓ submits by itself when the time is up` e `✓ records the reason of a wrong question in the mistake log`, e `Tests` sem `failed`.
  - Falha: uma linha com `×` ou `FAIL`.
  - Requer: `apps/web/src/features/mock-exam/exam-session.tsx`, `apps/web/src/features/mock-exam/exam-result.tsx`
- `simulado-cronometro.webm` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.timer.spec.ts -g simulado-cronometro`
  - Título: Vídeo do cronômetro avisando e entregando
  - Prova: em movimento, o cronômetro do modo prova avisa aos 30, 10 e 5 minutos, oculta e mostra o tempo e entrega o simulado sozinho no fim ([project/testing-10], RF-55, RF-58, CT-32).
  - Trecho: a pílula mudando para o tom de aviso, o tempo oculto como "tempo" e a troca para a tela de resultado ao chegar a zero.
  - Falha: o número parado, nenhum aviso, ou o simulado continuando depois do fim.
  - Requer: `apps/web/src/features/mock-exam/exam-timer.tsx`, `apps/web/e2e/mock-exam.timer.spec.ts`
- `simulado-prova-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-prova-360-claro`
  - Título: Questão do modo prova a 360 px
  - Prova: no celular, a questão tem o cronômetro, o modo, o marcar para revisar e nenhuma dica (RF-53, CT-30).
  - Trecho: o `Timer` na primeira linha, "Modo prova", "Marcada para revisar" e a ausência de dicas.
  - Falha: dicas visíveis, cronômetro ausente ou rolagem lateral.
  - Requer: `apps/web/src/features/mock-exam/exam-session.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-prova-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-prova-1280-escuro`
  - Título: Questão do modo prova a 1280 px no escuro
  - Prova: no computador e no tema escuro, a questão mantém a largura de leitura e o contraste (RF-53).
  - Trecho: o enunciado em coluna de leitura e a pílula do tempo legível.
  - Falha: texto sem contraste ou linha de leitura esticada pela tela toda.
  - Requer: `apps/web/src/features/mock-exam/exam-session.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-treino-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-treino-360-claro`
  - Título: Modo treino sem tempo e com dicas
  - Prova: o modo treino não tem cronômetro e mostra a escada de dicas (RF-54, CT-31).
  - Trecho: "Modo treino", sem a pílula do tempo, e a primeira dica.
  - Falha: o cronômetro aparece ou as dicas somem.
  - Requer: `apps/web/src/features/mock-exam/exam-session.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-grade-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-grade-360-claro`
  - Título: Grade de questões no painel inferior
  - Prova: a grade abre no `BottomSheet` com os três estados distinguidos por ícone e texto, não só por cor (RF-56, CT-30).
  - Trecho: a legenda "respondida", "marcada" e "em branco" e os números com o ícone de cada estado.
  - Falha: estados só por cor, grade fora do painel ou números menores que o alvo de toque.
  - Requer: `apps/web/src/features/mock-exam/exam-navigator.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-confirmar-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-confirmar-360-escuro`
  - Título: Confirmação da entrega com brancas e marcadas
  - Prova: entregar pede confirmação com o número de questões em branco e marcadas (RF-57, CT-30).
  - Trecho: "Entregar o simulado?", "2 em branco" e "1 marcada", com "Voltar às questões".
  - Falha: entrega direta sem diálogo ou diálogo sem os números.
  - Requer: `apps/web/src/features/mock-exam/submit-confirm.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-resultado-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-resultado-360-claro`
  - Título: Resultado por área e onde você travou
  - Prova: o resultado abre pelo que melhorar, mostra acertos e peso por área e pergunta "onde você travou?" nas erradas (RF-59, RF-60, CT-33).
  - Trecho: "O que mais rende agora: Matemática", "peso 2", as barras por área e o seletor de motivo.
  - Falha: a primeira frase é a nota, área sem peso, ou erro em vermelho de perigo.
  - Requer: `apps/web/src/features/mock-exam/exam-result.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-resultado-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-resultado-1280-escuro`
  - Título: Resultado a 1280 px no tema escuro
  - Prova: no computador e no tema escuro, as barras por área e a lista ficam legíveis (RF-59).
  - Trecho: as barras com "1 de 4" e "2 de 2" e os selos de estado com contraste.
  - Falha: barras sem texto do valor ou selos sem contraste.
  - Requer: `apps/web/src/features/mock-exam/exam-result.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulados-vazio-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulados-vazio-360-claro`
  - Título: Simulados sem nenhum simulado no pacote
  - Prova: sem simulado importado, a tela explica o estado ([project/frontend-12]).
  - Trecho: o título e a descrição do `EmptyState`.
  - Falha: tela em branco ou um botão "Começar" sem simulado.
  - Requer: `apps/web/src/features/mock-exam/mock-exam-list.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-carregando-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-carregando-360-claro`
  - Título: Simulado carregando com skeleton
  - Prova: enquanto a tentativa chega, a tela mostra o skeleton ([project/frontend-04]).
  - Trecho: os blocos do `Skeleton` no lugar da questão.
  - Falha: tela em branco ou cronômetro zerado antes de carregar.
  - Requer: `apps/web/src/features/mock-exam/exam-session.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
- `simulado-erro-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/mock-exam.print.spec.ts -g simulado-erro-1280-claro`
  - Título: Simulado com erro e tentar de novo
  - Prova: uma falha da API mostra o `ErrorState` com a ação de tentar de novo ([project/frontend-12]).
  - Trecho: o título do erro e o botão "Tentar de novo".
  - Falha: tela em branco ou erro técnico cru.
  - Requer: `apps/web/src/features/mock-exam/exam-session.tsx`, `apps/web/e2e/mock-exam.print.spec.ts`
