<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Feature `apps/web/src/features/question/` com quatro componentes de apresentação (`QuestionView`, `HintLadder`, `WorkedSolution`, `MistakeReasonPicker`), duas funções puras (`buildAnswerOptions` e `MISTAKE_REASONS`/`hintForReason`), os hooks do TanStack Query e a rota em modo foco `/questions/$questionId`, filha de `rootRoute`, com o `FocusLayout` e o `ScreenState` da TASK-05. Consome `GET /api/v1/questions/{id}` (TASK-08), `POST /api/v1/questions/{id}/answers` e `POST /api/v1/mistake-logs` (TASK-10). Fórmulas no enunciado e na resolução pelo `MathProse` da TASK-18 (o `Prose` da Vega com `remark-math`, que carrega o KaTeX só quando há fórmula).

**Decisões:**
- **Alternativas com o `RadioGroup` `card` da Vega**, com `tone` e `adornment` depois da resposta: a certa em `success`, a escolhida em `neutral` com "sua resposta" (RF-41, RN-14). Descartado: um componente de alternativa próprio.
- **Dica 3 = `WorkedSolution`**: as dicas 1 e 2 vêm de `hints[0]` e `hints[1]`; `hints[2]`, se houver, vira a introdução da resolução, e as linhas vêm de `solution_lines` ([project/pedagogy-02]).
- **Questão sem dicas:** um único botão "Ver a resolução", que conta como a dica 3 (`hints_opened: 3`), porque ver a resolução é o mesmo apoio da dica 3 (RF-44, RN-05).
- **Registro no caderno, pelo contrato da TASK-10:** o `POST .../answers` corrige e abre a entrada (`trigger` `wrong_answer` no erro, `needed_solution` com a dica 3 e acerto, CB-14); quando a entrada volta com `needs_reason`, a tela mostra o `MistakeReasonPicker`, e a escolha vai por `POST /api/v1/mistake-logs`. O "Continuar" depois de um erro só aparece com o motivo registrado; o "Pular e continuar" do protótipo sai, para que todo erro chegue ao caderno com motivo (RF-45, [project/pedagogy-04]).
- **`startHint` e `from` como parâmetros de busca da rota**, já nesta tarefa: o caderno de erros (TASK-20) abre a questão começando pela dica do motivo (RF-48) sem alterar os arquivos daqui. Com `startHint`, a escada começa naquela dica e as anteriores não são oferecidas, como descreve o ESTUDO-002.
- **`MISTAKE_REASONS` tipado pelo enum gerado** (`components['schemas']['MistakeReason']`), para o typecheck acusar qualquer divergência com o servidor; a TASK-20 reutiliza o mesmo módulo.
- **`danger` só na falha de envio** (falha de sistema), nunca no erro de estudo (RN-14).

**Riscos.** Os campos de `GET /api/v1/questions/{id}` (dicas, `solution_lines`, fonte, ano, procedência) vêm da TASK-08; o passo 1 regenera o `schema.d.ts`, e os tipos gerados mandam. O registro de "precisou da resolução" é feito pelo servidor (teste `third_hint_creates_entry_without_failure` da TASK-10); aqui se confere só que `hints_opened: 3` é enviado.

**Referências da spec.** RF-39 a RF-45, RN-05, RN-06, RN-07, RN-14, RN-15, CT-24, CT-25, CT-26, CB-13, CB-14, RNF-01, RNF-02, RNF-06; "Contratos e interfaces" (API e `questions/<id>.yaml`); ESTUDO-002, "Questão com as três dicas".

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts`, alterados também pelas telas da onda 5 (TASK-15, TASK-16, TASK-21, TASK-22, TASK-24 e TASK-25): o Coordenador as executa em sequência nesses arquivos.
