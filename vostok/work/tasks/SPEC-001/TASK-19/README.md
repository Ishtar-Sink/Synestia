# TASK-19: Questão com as três dicas

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 6
- **Dependências:** TASK-10, TASK-18

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Questão com as três dicas
- **Tipo:** historia
- **Descrição:** `QuestionView`, `HintLadder`, `WorkedSolution` e `MistakeReasonPicker`.
- **Critérios de aceite:**
  - [ ] As dicas abrem em ordem, cada uma só depois da anterior, e as abertas continuam visíveis (RF-39, CT-24).
  - [ ] A dica 3 mostra a resolução linha por linha, com um "Por quê?" recolhível em cada linha (RF-40, CT-24).
  - [ ] Depois de responder, a alternativa certa aparece em `success` e a escolhida errada em tom neutro como "sua resposta", sem `danger` (RF-41, CT-25).
  - [ ] Depois de um erro, a questão pergunta onde o usuário travou, com os cinco motivos fixos (RF-42, CT-25).
  - [ ] Fonte e ano aparecem sempre, e o selo "Gerada por IA · ainda não revisada" aparece numa questão `ai_unreviewed` (RF-43, CT-26).
  - [ ] Uma questão sem dicas mostra só a resolução, sem a escada (RF-44, CB-13, CT-26).
  - [ ] O erro é registrado no caderno com a questão, a resposta e o motivo, e a abertura da dica 3 é enviada para o registro de "precisou da resolução", mesmo com acerto (RF-45, CB-14).
  - [ ] A tela tem os estados carregando, erro (com "Tentar de novo") e vazio (questão não encontrada), e a saída com resposta pendente pede confirmação (persona, RF-19, RF-68).
  - [ ] A questão funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe.
  - [ ] Typecheck e lint do app sem erro nem warning, e os testes da base e das fórmulas continuam passando.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-10, TASK-18
