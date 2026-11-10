# TASK-09: Tela de importação

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 5
- **Dependências:** TASK-05, TASK-08

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Tela de importação
- **Tipo:** historia
- **Descrição:** Upload, progresso por etapa, resumo e lista de erros do pacote (`ImportReport`).
- **Critérios de aceite:**
  - [ ] A importação mostra o progresso por etapa: o envio do arquivo com a porcentagem e, depois, a validação e a gravação com a barra em movimento (RF-12).
  - [ ] No fim, o resumo mostra temas, tópicos, lições, questões, cartões, propostas e simulados do pacote importado (RF-12).
  - [ ] Um pacote com qualquer item inválido aparece como recusado, com "Nada foi importado." e a lista de erros, cada um com o caminho do item e o motivo traduzido (RF-11).
  - [ ] O pacote duplicado e a falha do servidor têm mensagem própria, e nenhum erro de pacote usa o tom `danger`.
  - [ ] A tela tem os estados vazio (com explicação), carregando (etapas) e erro, a 360 e a 1280 px, nos dois temas e sem violação de axe.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05, TASK-08
