# TASK-05: Base do app web

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 2
- **Dependências:** TASK-01

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Base do app web
- **Tipo:** historia
- **Descrição:** App React com a Vega 0.3.0, `AppShell`, menu da conta, `FocusLayout`, estados de tela, rodapé com o código-fonte e i18n.
- **Critérios de aceite:**
  - [ ] O app sobe com a Vega 0.3.0, passa no lint e no typecheck sem warnings, e o build fica dentro de 170 KB na primeira tela.
  - [ ] A navegação mostra Hoje, Estudar, Revisar e Simulados na barra inferior abaixo de 720 px e na barra lateral a partir de 720 px (RF-16, CT-12).
  - [ ] O menu da conta abre, pelo avatar e pelo nome, Configurações, Alternar tema e Sair, e Alternar tema troca e guarda o tema (RF-17, CT-12).
  - [ ] O modo foco tem o cabeçalho com sair, título, posição e progresso, sem a navegação, e a ação principal fixa embaixo com 48 px (RF-18).
  - [ ] Sair do modo foco pede confirmação só quando há resposta escolhida e não enviada (RF-19, CT-13).
  - [ ] O título longo do modo foco corta com reticências numa linha a 360 px (CB-16).
  - [ ] Toda tela tem os estados vazio com texto explicativo, carregando com `Skeleton` e erro com nova tentativa, pelo `ScreenState` (RF-68, CT-37).
  - [ ] O rodapé mostra a versão, o link para o código-fonte da versão em uso e o crédito "Feito com Synestia", sem opção de esconder o link (RF-67, CT-37).
  - [ ] Todos os textos da interface vêm do `common.json`, e as telas passam no axe a 360 e a 1280 px, nos temas claro e escuro.
  - [ ] A CI roda o build, o orçamento da primeira tela, o e2e e o Lighthouse no job `web`.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-01
