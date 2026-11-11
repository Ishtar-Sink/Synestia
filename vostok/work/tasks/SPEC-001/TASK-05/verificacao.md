### Baseline

- `git ls-files -- docs/estudos docs/kt docs/prototipo | sort`
- `python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print(sorted(w['jobs']))"`
- `python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print([s.get('run') for s in w['jobs']['web']['steps'] if s.get('run')])"` (muda): o job `web` ganha os passos de build, orçamento, Chromium, e2e e Lighthouse

### Verificação

```bash
pnpm install
pnpm --filter @synestia/web lint
pnpm --filter @synestia/web typecheck
# evidência: web-app-unit.txt
pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose
# evidência: entry-budget.txt
pnpm --filter @synestia/web build && pnpm --filter @synestia/web check:budget
# evidência: app-shell-e2e.txt
pnpm --filter @synestia/web exec playwright test e2e/app-shell.spec.ts
# evidência: ci-web-steps.txt
python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print([s.get('run') for s in w['jobs']['web']['steps'] if s.get('run')])"
```

### Evidências

- `web-app-unit.txt` (automática, da verificação)
  - Título: Testes do shell, do menu, do foco e dos estados
  - Prova: os testes de componente do `AppLayout`, do `AccountMenu`, do `FocusLayout`, do `ScreenState`, do `FooterCredits` e do tema passam com axe sem violações (RF-16, RF-17, RF-18, RF-19, RF-67, RF-68, CT-37).
  - Trecho: as linhas `✓` de `shows the bottom nav below 720 px`, `opens Configurações, Alternar tema and Sair from the name`, `asks for confirmation with a pending answer`, `shows the error state with retry` e `links to the source code of the running version`, e `Tests` sem `failed`.
  - Falha: uma linha `×` ou o resumo com `failed`.
- `entry-budget.txt` (automática, da verificação)
  - Título: Primeira tela dentro de 170 KB
  - Prova: o build de produção termina e o JavaScript da primeira tela, com gzip, fica dentro do orçamento da RNF-03.
  - Trecho: a linha `total ... KB (limit 170 KB)` e `budget: ok`.
  - Falha: erro do `tsc` ou do `vite build`, ou `budget: exceeded`.
- `app-shell-e2e.txt` (automática, da verificação)
  - Título: Navegação, menu e modo foco no navegador
  - Prova: no Chromium, a `BottomNav` aparece a 360 px e a `Sidebar` a 720 e 1280 px, o menu abre as três opções, a saída do foco só pede confirmação com resposta pendente e o título longo corta com reticências (CT-12, CT-13, CB-16).
  - Trecho: as linhas `✓` de `shows the bottom nav below 720 px and the sidebar from 720 px`, `asks for confirmation with a pending answer` e `truncates a long title at 360 px`, e `passed` sem `failed`.
  - Falha: uma linha `✘` ou `failed` no resumo.
- `ci-web-steps.txt` (automática, da verificação)
  - Título: CI do app com build, e2e e Lighthouse
  - Prova: o job `web` da CI passa a rodar o build, o orçamento da primeira tela, o e2e e o Lighthouse CI (RNF-03, RNF-04).
  - Trecho: a lista com `pnpm --filter @synestia/web check:budget`, `pnpm --filter @synestia/web test:e2e` e `pnpm --filter @synestia/web exec lhci autorun`.
  - Falha: a lista sem um desses passos.
- `shell-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g shell-360-claro`
  - Requer: `apps/web/src/app/app-shell.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Shell a 360 px com a barra inferior, tema claro
  - Prova: abaixo de 720 px, a navegação fica na `BottomNav` com Hoje, Estudar, Revisar e Simulados, e o topo tem a marca e o avatar (RF-16, CT-12).
  - Trecho: a barra inferior com os quatro destinos, Hoje marcado, e o rodapé com "Código-fonte desta versão".
  - Falha: a `Sidebar` aparecendo a 360 px, rolagem horizontal ou o teste falhando por violação de axe.
- `shell-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g shell-1280-escuro`
  - Requer: `apps/web/src/app/app-shell.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Shell a 1280 px com a barra lateral, tema escuro
  - Prova: a partir de 720 px, a navegação fica na `Sidebar`, com a marca no topo e a conta no rodapé, no tema escuro (RF-16, CT-12).
  - Trecho: a barra lateral com Estudar marcado e o menu da conta embaixo, em cores do tema escuro.
  - Falha: a barra inferior a 1280 px, o tema claro no lugar do escuro ou violação de axe.
- `menu-conta-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g menu-conta-1280-claro`
  - Requer: `apps/web/src/app/account-menu.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Menu da conta aberto a 1280 px
  - Prova: o menu da conta abre, pelo avatar e pelo nome, as opções Configurações, Alternar tema e Sair (RF-17, CT-12).
  - Trecho: as três opções com os ícones, Sair por último.
  - Falha: menu fechado, opção faltando ou violação de axe.
- `menu-conta-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g menu-conta-360-escuro`
  - Requer: `apps/web/src/app/account-menu.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Menu da conta aberto a 360 px, tema escuro
  - Prova: no celular, o menu abre pelo avatar do topo, sem sair da tela (RF-17).
  - Trecho: o menu ancorado no avatar, com as três opções inteiras dentro dos 360 px.
  - Falha: menu cortado na borda ou violação de axe.
- `foco-titulo-longo-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g foco-titulo-longo-360-claro`
  - Requer: `apps/web/src/app/focus-layout.tsx`, `apps/web/src/app/preview-routes.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Modo foco a 360 px com título longo
  - Prova: o modo foco tem o `FocusHeader` com sair, título, posição e progresso, a ação principal fixa embaixo e o título longo cortado com reticências (RF-18, CB-16).
  - Trecho: o título numa linha terminando em "…", "3/8" à direita e o botão "Continuar" na largura da tela.
  - Falha: título quebrando em duas linhas, a barra de navegação visível ou violação de axe.
- `foco-confirmacao-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g foco-confirmacao-1280-escuro`
  - Requer: `apps/web/src/app/focus-layout.tsx`, `apps/web/src/app/preview-routes.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Confirmação de saída do modo foco
  - Prova: com uma resposta escolhida e não enviada, sair pede confirmação (RF-19, CT-13).
  - Trecho: o diálogo "Sair sem responder?" com "Continuar aqui" e "Sair".
  - Falha: a tela sai sem o diálogo ou violação de axe.
- `estado-vazio-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g estado-vazio-360-claro`
  - Requer: `apps/web/src/app/screen-states.tsx`, `apps/web/src/app/preview-routes.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Estado vazio com texto explicativo
  - Prova: o estado vazio tem título e explicação (RF-68, CT-37).
  - Trecho: "Nada por aqui ainda" e a frase que explica o que aparece ali.
  - Falha: tela em branco ou sem explicação.
- `estado-carregando-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g estado-carregando-360-escuro`
  - Requer: `apps/web/src/app/screen-states.tsx`, `apps/web/src/app/preview-routes.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Estado carregando com Skeleton
  - Prova: enquanto a resposta não chega, a tela mostra o `Skeleton` (RF-68, CT-37).
  - Trecho: as linhas cinzas do esqueleto, visíveis no tema escuro.
  - Falha: spinner, tela em branco ou esqueleto invisível no escuro.
- `estado-erro-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/app-shell.print.spec.ts -g estado-erro-1280-claro`
  - Requer: `apps/web/src/app/screen-states.tsx`, `apps/web/src/app/preview-routes.tsx`, `apps/web/e2e/app-shell.print.spec.ts`
  - Título: Estado de erro com tentar de novo
  - Prova: um erro do servidor mostra o `ErrorState` com a mensagem traduzida e o botão de nova tentativa (RF-68, CT-37).
  - Trecho: "Não foi possível carregar.", a mensagem de `errors.unknown` e o botão "Tentar de novo".
  - Falha: o `code` cru na tela, mensagem em inglês ou sem o botão.
