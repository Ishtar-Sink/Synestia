### Concluída quando

- [x] O app sobe com a Vega 0.3.0, passa no lint e no typecheck sem warnings, e o build fica dentro de 170 KB na primeira tela.

  > Como comprovar: abrir `entry-budget.txt` e ver o build sem erro e a linha `budget: ok`; o lint e o typecheck da Verificação terminam com código 0.

- [x] A navegação mostra Hoje, Estudar, Revisar e Simulados na barra inferior abaixo de 720 px e na barra lateral a partir de 720 px (RF-16, CT-12).

  > Como comprovar: abrir os prints `shell-360-claro.png` (barra inferior) e `shell-1280-escuro.png` (barra lateral) e ver o teste `shows the bottom nav below 720 px and the sidebar from 720 px` passando em `app-shell-e2e.txt`.

- [x] O menu da conta abre, pelo avatar e pelo nome, Configurações, Alternar tema e Sair, e Alternar tema troca e guarda o tema (RF-17, CT-12).

  > Como comprovar: abrir `menu-conta-1280-claro.png` e `menu-conta-360-escuro.png` com as três opções, e ver `toggles the theme from the menu` passando em `web-app-unit.txt`.

- [x] O modo foco tem o cabeçalho com sair, título, posição e progresso, sem a navegação, e a ação principal fixa embaixo com 48 px (RF-18).

  > Como comprovar: abrir `foco-titulo-longo-360-claro.png` e ver o cabeçalho, nenhuma barra de navegação e o botão "Continuar" na largura da tela.

- [x] Sair do modo foco pede confirmação só quando há resposta escolhida e não enviada (RF-19, CT-13).

  > Como comprovar: abrir `foco-confirmacao-1280-escuro.png` com o diálogo "Sair sem responder?", e ver `exits directly without a pending answer` e `asks for confirmation with a pending answer` passando em `app-shell-e2e.txt`.

- [x] O título longo do modo foco corta com reticências numa linha a 360 px (CB-16).

  > Como comprovar: no print `foco-titulo-longo-360-claro.png`, o título termina em "…" numa linha só; em `app-shell-e2e.txt`, `truncates a long title at 360 px` passa.

- [x] Toda tela tem os estados vazio com texto explicativo, carregando com `Skeleton` e erro com nova tentativa, pelo `ScreenState` (RF-68, CT-37).

  > Como comprovar: abrir `estado-vazio-360-claro.png`, `estado-carregando-360-escuro.png` e `estado-erro-1280-claro.png`, e ver os testes de `ScreenState` passando em `web-app-unit.txt`.

- [x] O rodapé mostra a versão, o link para o código-fonte da versão em uso e o crédito "Feito com Synestia", sem opção de esconder o link (RF-67, CT-37).

  > Como comprovar: no print `shell-360-claro.png`, o rodapé com "Código-fonte desta versão" e "Feito com Synestia · AGPL-3.0"; em `web-app-unit.txt`, `links to the source code of the running version` passa.

- [x] Todos os textos da interface vêm do `common.json`, e as telas passam no axe a 360 e a 1280 px, nos temas claro e escuro.

  > Como comprovar: o lint termina sem erro de `react/jsx-no-literals`, e todos os prints foram gravados (o spec de prints falha quando o axe acha violação).

- [x] A CI roda o build, o orçamento da primeira tela, o e2e e o Lighthouse no job `web`.

  > Como comprovar: abrir `ci-web-steps.txt` e ver `check:budget`, `test:e2e` e `lhci autorun` na lista.
