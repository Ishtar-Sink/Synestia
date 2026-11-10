# TASK-15: Telas de Estudar e tópico

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 6
- **Dependências:** TASK-05, TASK-10

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Telas de Estudar e tópico
- **Tipo:** historia
- **Descrição:** Temas, tópicos com o domínio em faixas e a lista de lições e questões.
- **Critérios de aceite:**
  - [ ] Estudar lista os temas e os tópicos, cada tópico com a faixa de domínio (Começando, Praticando ou Firme) escrita e em pontos (RF-27).
  - [ ] A faixa mostrada acompanha o domínio calculado pelo servidor e muda de Começando para Praticando e para Firme (CT-16).
  - [ ] O tópico lista as lições em ordem, com o estado de cada uma, e as questões para praticar, e abre a lição e a questão em modo foco (RF-28).
  - [ ] As duas telas têm os estados vazio (com explicação), carregando e erro, e o tópico inexistente leva de volta a Estudar.
  - [ ] As telas funcionam a 360 e a 1280 px, nos dois temas, por teclado, sem rolagem horizontal, sem violação de axe e sem o tom `danger`.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05, TASK-10
