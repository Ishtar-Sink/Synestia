# TASK-16: Lição em passos

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 6
- **Dependências:** TASK-10, TASK-17, TASK-18

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Lição em passos
- **Tipo:** historia
- **Descrição:** `LessonStep` com os 8 blocos, perguntas intermediárias, resumo dos passos e retomada.
- **Critérios de aceite:**
  - [ ] A lição renderiza os 8 tipos de bloco: passo, pergunta intermediária, exemplo do cotidiano, conta armada, fórmula, armadilha, imagem ou tabela e "Agora você" (RF-29, CT-17).
  - [ ] A pergunta intermediária libera o próximo passo só depois de respondida (RF-30, CT-18).
  - [ ] Uma resposta errada mostra o porquê em tom neutro e oferece "Ver de novo este passo" e "Seguir" (RF-31, CT-18).
  - [ ] Os passos já feitos aparecem acima, em resumo (RF-32, CT-17).
  - [ ] O progresso é salvo a cada passo e a lição reabre exatamente no passo salvo (RF-20, CT-14).
  - [ ] A tela tem os estados carregando, erro (com "Tentar de novo") e vazio (lição sem passos), e uma falha ao salvar o progresso não trava a lição (persona, RF-68).
  - [ ] A lição funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe, e o foco vai para o passo novo a cada avanço.
  - [ ] Typecheck e lint do app sem erro nem warning, e os testes da base, da conta armada e das fórmulas continuam passando.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-10, TASK-17, TASK-18
