<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** App Vite + React 19 + TypeScript `strict` em `apps/web` ([project/stack-03]), sobre a Vega 0.3.0 ([project/stack-07]). A pasta `apps/web/src/app/` concentra o que todas as telas usam: `AppLayout` (o `AppShell` da Vega com `mobileNav="bottom"`), `AccountMenu` (`MenuButton`), `FocusLayout` (`FocusHeader`, ação fixa e `ConfirmDialog`), `ScreenState` (`EmptyState`, `LoadingState`/`Skeleton`, `ErrorState`), `FooterCredits`, o tema, o cliente `openapi-fetch` e o registro de rotas do TanStack Router. O i18n fica em `apps/web/src/i18n/pt-br/`, com um namespace por feature carregado sob demanda ([project/stack-08], [project/frontend-03]). A base de testes (`src/test/`, `e2e/support/`) é usada por todas as tarefas de tela.

**Contrato com as tarefas de tela (convenção da SPEC-001).**
- Cada tela troca o `component` da sua rota, ou acrescenta uma rota, em `apps/web/src/app/routes.tsx`, sempre com `lazyRouteComponent`, e acrescenta o namespace em `apps/web/src/i18n/pt-br/index.ts`.
- Telas de navegação são filhas de `appLayoutRoute` (id `_app`); telas de foco e de primeiro acesso são filhas de `rootRoute`, sem o shell.
- Caminhos dos destinos: `/`, `/study`, `/review`, `/mock-exams` e `/settings`. O destino atual também vale para `/topics/*` (Estudar) e `/mistake-log` (Revisar), já previstos em `NAV_SECTIONS`.
- `RouterContext.session` (`account` e `signOut`) é preenchido pela TASK-07 no `beforeLoad` da `appLayoutRoute`; até lá, o menu mostra "Conta".

**Decisões:**
- **Rotas por código com `lazyRouteComponent`**, e não por arquivo com o plugin do TanStack: um gerador a menos e o registro num lugar só, que o Coordenador sequencia. Descartado o roteamento por arquivos, que criaria `routeTree.gen.ts` compartilhado e gerado.
- **Destinos começam com `UpcomingScreen`** (um `EmptyState`), trocados pelas TASK-15, TASK-21, TASK-22, TASK-23 e TASK-25. A alternativa, deixar a rota fora até a tela existir, quebraria os links tipados da navegação.
- **Rotas `/__preview/*` só em desenvolvimento** (`import.meta.env.DEV`, removidas do build), para os prints e o e2e do `FocusLayout` e dos estados antes de existir uma tela com dados. Descartado o teste de componente do Playwright, que exigiria outra ferramenta ([project/stack-11]).
- **Backend próprio do i18next** (uma função `read` sobre `import()` dos JSON), em vez do `i18next-resources-to-backend` ou do `i18next-http-backend`: o Vite já divide os JSON em chunks, sem dependência a mais.
- **Lint de texto literal com `react/jsx-no-literals`** (do `eslint-plugin-react`) atende à RNF-06; os `labels` passados à Vega são conferidos pelos testes de componente, que buscam o texto do `common.json`.
- **`apiClient` com `fetch` por função**, para os testes trocarem o `fetch` global depois da criação do cliente. O nome do cookie e do cabeçalho de CSRF segue o `csrf.rs` da TASK-04 (mesma onda); sem ele, `synestia_csrf` e `x-csrf-token`.
- **Versão e URL do código-fonte no build** (`__SYNESTIA_VERSION__` e `__SYNESTIA_SOURCE_URL__`, padrão do `.env.example` da spec), porque a TASK-05 não depende do servidor. O link aponta para `<url>/tree/v<versão>` (RF-67, [project/frontend-10]).
- **Tema aplicado em `main.tsx`**, sem script inline no `index.html`, por causa da CSP sem inline (RNF-09); `data-theme="light"` no HTML evita o piscar no tema padrão ([project/frontend-06]).
- **`schema.d.ts` inicial é a saída do gerador para um documento sem rotas**: a TASK-04 roda em paralelo, e cada tarefa que consome API roda `gen:api` e altera o arquivo.
- **Orçamento da primeira tela por script próprio** (`check-entry-budget.mjs`, gzip pelo manifesto do Vite), sem plugin novo; o `--forbid-text` serve à TASK-18 para provar que o KaTeX não entrou na primeira tela.
- **Lighthouse CI na CI** só em `/`, como prometido pela TASK-01; as demais telas principais (RNF-04) entram quando existirem.
- **Prints com `-g <nome>`**: cada teste do spec de prints grava um PNG com o nome do próprio teste, para que cada evidência rode só o seu print.

**Dependências novas** ([project/stack-11]): as da convenção do app, mais `intl-messageformat` (par exigido pelo `i18next-icu`), `@lhci/cli` (Lighthouse CI, Apache-2.0), `eslint-plugin-react` (regra de texto literal), `@eslint/js`, `typescript-eslint`, `eslint-plugin-react-hooks` e `eslint-plugin-jsx-a11y` (o mesmo lint da Vega), `@types/*` e `jsdom`.

**Riscos.**
- `routes.tsx` cresce a cada tela; perto de 200 linhas ([project/code-style-10]), as rotas de foco passam para um arquivo próprio do `app/`.
- Estado offline ([project/frontend-12]) fica na SPEC-002, junto do `ConnectionStatus`.
- O `pnpm-lock.yaml` muda com as dependências novas; é efeito do `pnpm install`, não um arquivo editado à mão.
- O lint de estilos sem valores literais (RNF-05) não entra aqui; nesta tarefa, os CSS usam só os tokens de `../vega/src/theme/tokens.css` (`--s*`, `--radius-*`, `--font-size-*`, cores).

**Referências da spec.** RF-16, RF-17, RF-18, RF-19, RF-67, RF-68, CT-12, CT-13, CT-37, CB-16; RNF-01 a RNF-07; "Componentes afetados" (`apps/web/package.json`, `apps/web/src/app/`, `apps/web/src/i18n/pt-br/`); CA-06 e CA-18.

**Arquivos em comum com a onda.** `.github/workflows/ci.yml`, também alterado pela TASK-04 (mesma onda 2, cobertura do Rust): a TASK-05 só mexe no job `web`. `package.json` e `pnpm-workspace.yaml` da raiz são lidos, não alterados. A TASK-02 (mesma onda) cria `packages/package-schema`, sem arquivo em comum.

**O que foi feito na execução.**
- **Contornos de comportamento da Vega 0.3.0**, a remover quando a Vega 0.3.1 sair (KT-003): `src/app/global.css` com `html, body { margin: 0 }`, importado em `main.tsx` depois dos estilos da Vega, porque a Vega não traz reset e a margem de 8 px afastava a `BottomNav` e o rodapé fixo da borda da tela; `className` com `padding-inline: var(--s4)` no `FocusHeader` do `FocusLayout`, que não tem padding horizontal.
- **Menu da conta**: `placement="right-end"` na barra lateral e `bottom-end` na barra superior compacta. Na lateral, a raiz do `MenuButton` ocupa a largura toda (`.side`) e o gatilho (`.sideTrigger`) mostra avatar, nome com reticências e um `ChevronRightIcon`, com altura mínima de 48 px e fundo de hover e de `aria-expanded`. O menu abrir para cima, dentro da barra, foi testado e descartado: o padrão do ecossistema é o menu à direita da barra lateral. A Vega ainda posiciona o `right-end` a partir da raiz do `MenuButton`, e o menu começa 4 px sobre a borda da barra (borda em x = 240, menu em x = 236 a 1280 px); a correção é o item 1 do KT-003.
- **Testes de componente sem avisos de `act`**: o `renderScreen` (`src/test/render-screen.tsx`) envolve o `render` e o `router.load()` em `await act(...)`, porque o carregamento assíncrono do TanStack Router atualizava o estado fora do `act`.
- **Prints do menu**: o spec de prints espera o `menu` visível antes do axe e da captura; sem isso, o print às vezes saía com o menu ainda fechado.

**Pontos de atenção.**
- Quando a Vega 0.3.1 sair, remover `global.css`, o `padding-inline` do `FocusLayout` e o `className` de largura do `AccountMenu`, e refazer os prints do shell, do menu e do foco.
- Os prints do menu dependem da posição calculada pela Vega; uma mudança no `MenuButton` muda os prints sem mudar o código do Synestia.
