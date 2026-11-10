# TASK-11: Contexto de revisão

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 6
- **Dependências:** TASK-06, TASK-08, TASK-10

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Contexto de revisão
- **Tipo:** historia
- **Descrição:** Log imutável de revisões e cartões devidos (com `last_reviewed_at`), com o limite da data-alvo, e o adaptador real da porta `ReviewProgress` do estudo no lugar do `NoReviewsYet`.
- **Critérios de aceite:**
  - [ ] Cada revisão fica gravada num log com o cartão, a nota de 1 a 4 e o momento, e o banco recusa alterar ou apagar uma linha do log (RF-51, CT-28).
  - [ ] Reenviar a mesma revisão não cria uma segunda linha no log (RF-51).
  - [ ] Um intervalo que passaria da data-alvo é cortado na véspera da prova, e a resposta avisa que o corte atuou (RF-50, CB-11).
  - [ ] Com a data-alvo já passada ou sem data-alvo, o intervalo do FSRS vale sem corte (RF-50, CB-12).
  - [ ] A lista de cartões devidos mostra os novos e os vencidos, esconde o revisado até a data agendada e o devolve quando o relógio chega nela (CT-28).
  - [ ] Cada cartão devido traz o momento da última revisão (`last_reviewed_at`), vazio nos cartões novos e atualizado a cada revisão, para o agendador do app calcular os intervalos (CT-28).
  - [ ] O domínio em faixas passa a usar as revisões reais: o tópico sai de "começando" com a primeira revisão e fica "firme" só com todos os cartões a 21 dias ou mais de estabilidade e nenhum erro aberto (RN-10, CT-16).
  - [ ] A missão do dia mostra a revisão com o mesmo número de cartões da lista de devidos, marca a revisão como feita quando nada mais vence no dia e a traz de volta quando os cartões vencem (RF-22, CT-28).
  - [ ] As rotas `POST /api/v1/reviews` e `GET /api/v1/reviews/due` estão no OpenAPI, e o código passa no `clippy` e no `fmt` sem avisos.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-06, TASK-08, TASK-10
