# TASK-22: Tela Hoje

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 7
- **Dependências:** TASK-05, TASK-10, TASK-11

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Tela Hoje
- **Tipo:** historia
- **Descrição:** `TargetCountdown` com o `Countdown` da Vega, `DailyMission` e continuar de onde parou.
- **Critérios de aceite:**
  - [ ] Hoje mostra os dias até a data-alvo, calculados no fuso do usuário, atualiza quando a data muda e esconde a contagem sem data ou com ela passada (RF-21, CT-08).
  - [ ] A missão lista as revisões, o próximo passo de estudo e as questões, com o tempo estimado de cada item e o total (RF-22, RF-25, CT-15).
  - [ ] Um item da missão pode ser trocado por outro do mesmo tipo (RF-23, CT-15).
  - [ ] A missão curta, de cerca de 10 minutos, pode ser escolhida e desfeita (RF-24, CT-15).
  - [ ] "Continuar de onde parou" mostra a lição em andamento com o passo e leva a ela (RF-26, CT-14).
  - [ ] A tela tem os estados vazio, carregando e erro, com texto explicativo e ação, e nenhuma mensagem de cobrança por missão incompleta (RF-22).
  - [ ] A tela funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-21, RF-22).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-05, TASK-10, TASK-11
