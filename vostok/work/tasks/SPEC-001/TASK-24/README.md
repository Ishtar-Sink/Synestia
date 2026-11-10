# TASK-24: Editor de redação

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 6
- **Dependências:** TASK-05, TASK-13

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Editor de redação
- **Tipo:** historia
- **Descrição:** `EssayEditor` com contador de linhas, esqueleto de 4 parágrafos e salvamento a cada pausa.
- **Critérios de aceite:**
  - [ ] O editor estima as linhas pelo número de palavras, com 10 a 12 por linha, contra o limite da proposta (RF-61, CT-34).
  - [ ] Abaixo de 18 ou acima de 30 linhas, o contador avisa em tom neutro, sem bloquear o salvamento (CB-17).
  - [ ] O esqueleto de 4 parágrafos liga e desliga, com a função de cada parágrafo (RF-62, CT-34).
  - [ ] O rascunho é salvo no servidor a cada pausa na digitação e continua igual depois de recarregar a página (RF-63, CT-34).
  - [ ] As propostas importadas aparecem na lista, e o editor mostra a proposta com os textos de apoio e os limites de linhas (RF-61).
  - [ ] As telas têm os estados vazio, carregando e erro, e funcionam a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-61).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05, TASK-13
