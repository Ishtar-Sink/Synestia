# TASK-23: Telas do simulado

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 7
- **Dependências:** TASK-12, TASK-19

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Telas do simulado
- **Tipo:** historia
- **Descrição:** Modo prova e treino com o `Timer` da Vega, `ExamNavigator`, entrega e `AreaDiagnostic`.
- **Critérios de aceite:**
  - [ ] A tela Simulados lista os simulados importados, com questões, tempo e áreas vindos do pacote (RF-53).
  - [ ] O modo prova tem tempo, não tem dicas, permite marcar questões e é entregue no fim (RF-53, CT-30).
  - [ ] O modo treino tem dicas e não tem tempo (RF-54, CT-31).
  - [ ] O cronômetro é o `Timer` da Vega, pode ser ocultado e anuncia os avisos de 30, 10 e 5 minutos numa região `aria-live` educada (RF-55, CT-32, CA-20).
  - [ ] A grade de questões mostra em branco, respondida e marcada num `BottomSheet` (RF-56, CT-30).
  - [ ] A entrega pede confirmação com o número de questões em branco e de marcadas (RF-57, CT-30).
  - [ ] O modo prova é entregue sozinho quando o tempo acaba, inclusive quando o servidor já entregou ou a tentativa expirou (RF-58, CT-32, CB-15).
  - [ ] O resultado mostra acertos e peso por área e abre pelo que melhorar (RF-59, CT-33).
  - [ ] Cada questão errada do resultado pergunta "onde você travou?" e é registrada no caderno de erros com o motivo, sem tom de perigo (RF-60, CT-33).
  - [ ] As telas têm os estados vazio, carregando e erro, e funcionam a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-53, RF-59).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-12, TASK-19
