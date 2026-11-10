# TASK-12: Contexto de simulados

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 5
- **Dependências:** TASK-06, TASK-08

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Contexto de simulados
- **Tipo:** historia
- **Descrição:** Tentativas em modo prova e treino, tempo no servidor, entrega automática e resultado por área.
- **Critérios de aceite:**
  - [ ] O simulado em modo prova tem prazo contado no servidor, não entrega dicas nem gabarito e aceita marcar questões (RF-53).
  - [ ] O simulado em modo treino traz as dicas e a resolução e não tem prazo (RF-54).
  - [ ] Ao salvar as respostas, o servidor devolve quantas questões estão em branco e quantas estão marcadas, para a confirmação da entrega (RF-57).
  - [ ] Com o navegador fechado no meio da prova, o tempo continua no servidor: ao voltar, a tentativa retoma com o tempo restante ou aparece entregue se o prazo acabou (CB-15).
  - [ ] Quando o tempo acaba, o simulado em modo prova é entregue automaticamente, com o horário do prazo, e não aceita mais respostas (RF-58, CT-32).
  - [ ] O resultado mostra os acertos por área com o peso de cada uma, começando pela área que mais precisa melhorar, e lista as erradas com o gabarito (RF-59).
  - [ ] As três rotas de simulado estão no OpenAPI, e o código passa no `clippy` e no `fmt` sem avisos.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-06, TASK-08
