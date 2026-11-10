<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Feature `apps/web/src/features/lesson/` com a rota em modo foco `/lessons/$lessonId`, filha de `rootRoute`, com o `FocusLayout` e o `ScreenState` da TASK-05. Cada bloco da lição é um passo da tela; o `LessonStep` escolhe, por um `switch` exaustivo em `block.type`, um componente para cada um dos 8 tipos. O estado da lição é um redutor puro (`lessonFlowReducer`), testado sem React. Consome `GET /api/v1/lessons/{id}` (blocos tipados, TASK-08) e `GET`/`PUT /api/v1/lessons/{id}/progress` (TASK-10). Reaproveita o `ColumnArithmeticWalkthrough` da TASK-17 e o `MathFormula` e o `MathProse` da TASK-18 (o KaTeX só carrega quando há fórmula).

**Decisões:**
- **Um bloco = um passo**, e o `step_index` é o índice do bloco. Descartado: agrupar blocos num passo, que exigiria um campo de agrupamento no pacote.
- **Conta armada como bloco próprio, com o `ColumnArithmeticWalkthrough`** (a pessoa avança os passos do motor dentro do bloco), em vez de ligar cada passo da lição a um estado da conta, como no protótipo. O contrato do bloco `column_arithmetic` só traz `operation`, `left` e `right`, e os passos vêm do motor (decisão 2 da spec).
- **"Ver de novo este passo" limpa a resposta e mantém o passo**, como o protótipo (`l-retry`); "Seguir" avança mesmo com o erro (RF-31, FA-04). A pergunta intermediária é corrigida no cliente, com o gabarito do bloco, sem ir ao caderno de erros: o caderno é das questões (RF-45).
- **Resumo dos passos gerado pelo cliente** (`summarizeStep`): primeira frase dos blocos de texto, pergunta e resposta certa nos de pergunta, legenda na mídia. Evita um campo `summary` a mais no schema do pacote.
- **Progresso salvo a cada avanço**, com o cache atualizado na hora e a missão do dia invalidada, para o "continuar de onde parou" de Hoje (RF-20, RF-26). Uma falha ao salvar vira um aviso `warning` e não trava a lição; o próximo avanço salva de novo o índice mais recente.
- **Foco no passo novo** a cada avanço, com a `section` `tabIndex={-1}` e um título visualmente oculto "Passo N de M", para teclado e leitor de tela (RNF-01, [project/frontend-11]).
- **Nenhum `danger` no erro de estudo** (RN-14, [project/pedagogy-05]).

**Riscos.** Os nomes dos campos de cada bloco vêm do schema do pacote (TASK-02) e do `schema.d.ts` gerado; o `switch` exaustivo e o typecheck acusam qualquer divergência. O servidor da TASK-10 aceita `step_index` só abaixo do número de blocos, então a conclusão não envia um índice a mais: o último passo salvo é o último bloco, e o "continuar de onde parou" de Hoje reabre nele.

**Referências da spec.** RF-20, RF-29 a RF-32, CT-14, CT-17, CT-18, FA-04, FA-05, RN-14, RNF-01, RNF-02, RNF-07, CA-09; "Contratos e interfaces" (API e `lessons/<id>.yaml`); ESTUDO-002, "Lição em passos".

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts`, alterados também pelas telas da onda 5 (TASK-15, TASK-19, TASK-21, TASK-22, TASK-24 e TASK-25): o Coordenador as executa em sequência nesses arquivos.
