# TASK-20: Caderno de erros

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 8
- **Dependências:** TASK-19, TASK-21

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Caderno de erros
- **Tipo:** historia
- **Descrição:** Lista agrupada por motivo e tópico, superados, "Refazer agora" pela dica do motivo e o acesso pela navegação (abas Revisar/Caderno na área de revisão).
- **Critérios de aceite:**
  - [ ] O caderno agrupa as entradas abertas por motivo, na ordem fixa, e dentro de cada motivo por tópico, com quando cada uma volta (RF-47, CT-27).
  - [ ] As entradas já superadas aparecem num bloco próprio (RF-47).
  - [ ] "Refazer agora" abre a questão em modo foco começando pela dica ligada ao motivo registrado (RF-48, CT-27).
  - [ ] A tela tem os estados vazio (com a explicação da volta em 1, 3 e 7 dias), carregando e erro (com "Tentar de novo"), e nunca usa o tom de perigo no erro de estudo (persona, RF-68, RN-14).
  - [ ] O caderno é aberto pela navegação: a área Revisar tem as abas "Cartões do dia" e "Caderno de erros", como no protótipo, a aba atual fica marcada e o destino "Revisar" continua atual no caderno (RF-47).
  - [ ] A revisão de cartões continua funcionando depois de a consulta dos cartões devidos ser compartilhada com a aba "Cartões do dia" (RF-47).
  - [ ] O caderno funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe.
  - [ ] Typecheck e lint do app sem erro nem warning, e os testes da base e da questão continuam passando.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-19, TASK-21
