### Ler

- `vostok/work/specs/refined/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` (RF-20, RF-29 a RF-32, CT-14, CT-17, CT-18, FA-04, FA-05 e "Contratos e interfaces": `GET /api/v1/lessons/{id}`, `PUT /api/v1/lessons/{id}/progress` e os blocos de `lessons/<id>.yaml`)
- `packages/package-schema/` (campos de cada um dos 8 blocos da lição, da TASK-02)
- `apps/server/src/study/interface/` (`PUT` e `GET /api/v1/lessons/{id}/progress` da TASK-10, com `step_index` menor que o número de blocos)
- `apps/web/src/app/api/schema.d.ts` (busque `lessons` e os tipos dos blocos)
- `apps/web/src/app/api/client.ts`
- `apps/web/src/app/focus-layout.tsx` (props `title`, `position`, `progress`, `hasPendingAnswer`, `onExit`, `action`)
- `apps/web/src/app/screen-states.tsx` (`ScreenState`, com `isEmpty` e `empty`)
- `apps/web/src/app/routes.tsx` (`rootRoute` e o padrão `lazyRouteComponent`)
- `apps/web/src/i18n/pt-br/index.ts`
- `apps/web/src/features/column-arithmetic/components/column-arithmetic-walkthrough.tsx` (`ColumnArithmeticWalkthrough`, da TASK-17)
- `apps/web/src/features/math-formula/math-prose.tsx` e `math-formula.tsx` (`MathProse`, o `Prose` com fórmulas, e `MathFormula({ tex, display })`, da TASK-18)
- `apps/web/src/test/render-screen.tsx` (`renderScreen`)
- `apps/web/src/test/mock-fetch.ts` (`mockFetch`)
- `apps/web/e2e/support/print.ts` (`VIEWPORTS`, `preparePage`, `expectNoAxeViolations`, `savePrint`)
- `apps/web/e2e/support/mock-api.ts` (`mockApi`, com atraso ou erro por rota)
- `apps/web/e2e/app-shell.print.spec.ts` (padrão de um `test` por print)
- `docs/prototipo/index.html` (fn `viewLicao`, const `LESSON`)
- `docs/estudos/ESTUDO-002-interface-e-experiencia.md` (seções "Lição em passos" e "Conteúdo matemático")
- `../vega/src/radio-group/radio-group.types.ts`
- `../vega/src/callout/callout.types.ts`
- `../vega/src/prose/prose.types.ts`
- `../vega/src/button/button.tsx`
- `../vega/src/badge/badge.tsx`
- `vostok/rules/project/frontend.md`
- `vostok/rules/project/pedagogy.md`
- `vostok/rules/project/language.md`
- `vostok/rules/project/testing.md`
- `vostok/rules/project/code-style.md`

### Mudar

- `apps/web/src/features/lesson/lesson-blocks.ts` (criar): o tipo `LessonBlock` (união dos 8 blocos, do `schema.d.ts`) e `isQuestionBlock`.
- `apps/web/src/features/lesson/summarize-step.ts` (criar): `summarizeStep`, o resumo curto de um passo feito, para a lista acima do passo atual (RF-32).
- `apps/web/src/features/lesson/summarize-step.test.ts` (criar): testes do resumo de cada tipo de bloco.
- `apps/web/src/features/lesson/use-lesson-flow.ts` (criar): o estado da lição (passo atual, escolha, resposta, ver de novo, seguir, concluir), como redutor puro com o hook em volta (RF-30, RF-31).
- `apps/web/src/features/lesson/use-lesson-flow.test.ts` (criar): testes do redutor.
- `apps/web/src/features/lesson/use-lesson.ts` (criar): hooks do TanStack Query para carregar a lição, ler o progresso salvo e salvar o progresso (RF-20).
- `apps/web/src/features/lesson/use-lesson.test.tsx` (criar): testes das chamadas à API.
- `apps/web/src/features/lesson/check-question.tsx` (criar): `CheckQuestion`, a pergunta intermediária com o porquê depois da resposta (RF-30, RF-31).
- `apps/web/src/features/lesson/check-question.test.tsx` (criar): testes da pergunta intermediária.
- `apps/web/src/features/lesson/everyday-example.tsx` (criar): `EverydayExample`, o exemplo do cotidiano em `Callout` `accent`.
- `apps/web/src/features/lesson/pitfall-note.tsx` (criar): `PitfallNote`, a armadilha em `Callout` `warning`.
- `apps/web/src/features/lesson/lesson-media.tsx` (criar): `LessonMedia`, imagem com legenda e texto alternativo ou tabela que rola na horizontal.
- `apps/web/src/features/lesson/your-turn.tsx` (criar): `YourTurn`, o "Agora você" com os primeiros passos feitos e a pergunta.
- `apps/web/src/features/lesson/lesson-step.tsx` (criar): `LessonStep`, que escolhe o componente de cada um dos 8 tipos de bloco (RF-29).
- `apps/web/src/features/lesson/lesson-step.test.tsx` (criar): um teste por tipo de bloco (CT-17).
- `apps/web/src/features/lesson/completed-steps.tsx` (criar): `CompletedSteps`, os passos feitos em resumo acima do atual (RF-32).
- `apps/web/src/features/lesson/completed-steps.test.tsx` (criar): testes do resumo.
- `apps/web/src/features/lesson/lesson-complete.tsx` (criar): `LessonComplete`, a tela de lição concluída.
- `apps/web/src/features/lesson/lesson-page.tsx` (criar): rota em modo foco, com os estados, a ação fixa, o salvamento e a retomada do progresso (RF-20, CT-14).
- `apps/web/src/features/lesson/lesson-page.test.tsx` (criar): testes da tela (CT-14, CT-17, CT-18, estados).
- `apps/web/src/i18n/pt-br/lesson.json` (criar): namespace `lesson`.
- `apps/web/src/i18n/pt-br/index.ts` (alterar): registra o namespace `lesson`.
- `apps/web/src/app/routes.tsx` (alterar): rota lazy `/lessons/$lessonId`, filha de `rootRoute` (modo foco, fora do `AppShell`).
- `apps/web/src/app/api/schema.d.ts` (alterar): regenerado por `gen:api` com as rotas da lição e do progresso.
- `apps/web/e2e/fixtures/lesson/` (criar): a lição de exemplo 287 ÷ 11 com os 8 tipos de bloco e o progresso salvo em passos diferentes.
- `apps/web/e2e/lesson.print.spec.ts` (criar): prints da lição a 360 e 1280 px, nos temas claro e escuro, com axe e conferência de rolagem horizontal.

### Passos

1. `apps/web/src/app/api/schema.d.ts` (alterar): rode `pnpm --filter @synestia/web gen:api` com o servidor das TASK-08 e TASK-10. Confira: o arquivo tem `"/api/v1/lessons/{id}"`, `"/api/v1/lessons/{id}/progress"`, os 8 tipos de bloco (`step`, `check`, `everyday`, `column_arithmetic`, `formula`, `pitfall`, `media`, `your_turn`) e o `get` e o `put` do progresso com `step_index`, e `pnpm --filter @synestia/web typecheck` termina com código 0.
2. `apps/web/src/features/lesson/lesson-blocks.ts` (criar): `export type LessonBlock = components['schemas']['LessonBlock']` (a união discriminada por `type` do `schema.d.ts`), `export type QuestionBlock = Extract<LessonBlock, { type: 'check' | 'your_turn' }>` e `export function isQuestionBlock(block: LessonBlock): block is QuestionBlock`. Confira: `pnpm --filter @synestia/web typecheck` termina com código 0.
3. `apps/web/src/features/lesson/summarize-step.test.ts` (criar): `describe('summarizeStep')` com `it('uses the first sentence of a text block')` (`step`, `everyday` e `pitfall`: a primeira frase, sem Markdown), `it('pairs a question with its right answer')` (`check` e `your_turn`: "Quantas vezes o 11 cabe no 28? 2"), `it('names the arithmetic and the formula')` (`column_arithmetic`: "Conta armada: 287 ÷ 11"; `formula`: "Fórmula do passo", de `t('summary.formula')`) e `it('uses the caption of a media block')`. Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/summarize-step.test.ts` falha porque o módulo não existe.
4. `apps/web/src/features/lesson/summarize-step.ts` (criar): `export function summarizeStep(block: LessonBlock, t: TFunction): string`, com um `switch` em `block.type` e as regras do passo 3; a primeira frase é o texto até o primeiro `.`, `?` ou `!` seguido de espaço, sem `*`, `_` e `` ` ``. Confira: o comando do passo 3 passa.
5. `apps/web/src/features/lesson/use-lesson-flow.test.ts` (criar): `describe('lessonFlowReducer')` com:
   - `it('starts at the saved step')`: `initLessonFlow({ total: 9, savedIndex: 3 })` dá `index: 3` (RF-20).
   - `it('blocks the next step until the question is answered')`: num bloco de pergunta, `next` sem `answer` não muda o `index` (RF-30).
   - `it('answers and keeps the choice')`: `choose('1')` e `answer` dão `answered: true`, `correct` conforme o gabarito.
   - `it('retries the same step after a wrong answer')`: `retry` limpa `choice` e `answered` sem mudar o `index` (RF-31).
   - `it('moves on after a wrong answer when the user chooses to')`: `next` depois de uma resposta errada avança (RF-31).
   - `it('finishes after the last step')`: `next` no último passo dá `finished: true`.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/use-lesson-flow.test.ts` falha.
6. `apps/web/src/features/lesson/use-lesson-flow.ts` (criar): `type LessonFlowState = { index; choice: string | null; answered: boolean; correct: boolean; finished: boolean }`, `type LessonFlowAction = { type: 'choose'; value } | { type: 'answer'; correctValue } | { type: 'retry' } | { type: 'next'; requiresAnswer: boolean; total }`, `export function initLessonFlow`, `export function lessonFlowReducer` (puros) e `export function useLessonFlow(blocks, savedIndex)` com `useReducer`. Confira: o comando do passo 5 passa.
7. `apps/web/src/features/lesson/use-lesson.test.tsx` (criar): com `mockFetch` de `apps/web/src/test/mock-fetch.ts`, `describe('lesson hooks')` com `it('loads the lesson with its blocks')`, `it('reads the saved progress')` (`GET /api/v1/lessons/l1/progress` com `{ step_index: 3 }` dá 3), `it('treats a lesson without progress as step 0')` (404 dá 0) e `it('saves the progress with the step index')` (`PUT /api/v1/lessons/l1/progress` com `{ step_index: 4 }`). Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/use-lesson.test.tsx` falha.
8. `apps/web/src/features/lesson/use-lesson.ts` (criar): `useLesson(id)` (`useQuery`, chave `['lessons', id]`), `useLessonProgress(id)` (`useQuery`, chave `['lessons', id, 'progress']`, que devolve `0` para 404) e `useSaveLessonProgress(id)` (`useMutation`, que grava o `step_index` no cache de `['lessons', id, 'progress']` e invalida `['daily-mission']`, para o "continuar de onde parou" de Hoje), com o cliente de `apps/web/src/app/api/client.ts`. Confira: o comando do passo 7 passa.
9. `apps/web/src/features/lesson/check-question.test.tsx` (criar): `describe('CheckQuestion')` com `it('renders the prompt and the options as a radio group')`, `it('shows why and praise after a right answer')` (`Callout` `success` "Isso!" com o porquê), `it('shows why in a neutral tone after a wrong answer')` (`Callout` `neutral` "Ainda não. Olha o porquê:", a certa com o selo "certa", a escolhida com "sua", nenhum `danger`, RF-31), `it('becomes read only after answering')` e `it('has no accessibility violations')`. Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/check-question.test.tsx` falha.
10. `apps/web/src/features/lesson/check-question.tsx` (criar): `export function CheckQuestion({ block, choice, answered, correct, onChoose })`, com o enunciado em `MathProse size="reading"`, `RadioGroup` (`hideLabel`, rótulo `block.prompt`, `readOnly` depois da resposta, tons `success`/`neutral` e selos `Badge` como no protótipo) e, depois da resposta, uma `<div aria-live="polite">` com o `Callout` do resultado e o `block.why`. Confira: o comando do passo 9 passa.
11. `apps/web/src/features/lesson/everyday-example.tsx`, `pitfall-note.tsx`, `lesson-media.tsx` e `your-turn.tsx` (criar):
   - `EverydayExample({ block })`: `Callout tone="accent"` com título `t('blocks.everyday')` ("No dia a dia") e o texto em `MathProse size="reading"`.
   - `PitfallNote({ block })`: `Callout tone="warning"` com `block.title` e o texto em `MathProse size="reading"`.
   - `LessonMedia({ block })`: para imagem, `<figure>` com `<img src alt loading="lazy">` e `<figcaption>`; para tabela, `<figure>` com o `MathProse` do Markdown da tabela (que já rola na horizontal) e `<figcaption>`.
   - `YourTurn({ block, …props do CheckQuestion })`: `Badge` `primary` com `PencilIcon` e `t('blocks.yourTurn')` ("Agora você"), a lista `block.given` com `CheckIcon` e o `CheckQuestion` da pergunta que falta.
   Confira: `pnpm --filter @synestia/web typecheck` termina com código 0.
12. `apps/web/src/features/lesson/lesson-step.test.tsx` (criar): `describe('LessonStep')` com um teste por tipo, usando um bloco da fixture 287 ÷ 11: `it('renders a step block')`, `it('renders a check block')`, `it('renders an everyday block in an accent callout')`, `it('renders a column_arithmetic block with the walkthrough')` (a figura "Conta armada: 287 dividido por 11"), `it('renders a formula block with MathFormula')`, `it('renders a pitfall block in a warning callout')`, `it('renders a media block with caption and alternative text')`, `it('renders a your_turn block with the given steps')` e `it('has no accessibility violations for every block type')` (CT-17). Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/lesson-step.test.tsx` falha.
13. `apps/web/src/features/lesson/lesson-step.tsx` (criar): `export function LessonStep({ block, flow, onChoose })`, num `<section tabIndex={-1} aria-labelledby>` cujo título visualmente oculto é `t('stepPosition', { current, total })`, com um `switch` exaustivo em `block.type` (o `never` no `default` garante os 8 tipos): `step` → `MathProse size="reading"`; `check` → `CheckQuestion`; `everyday` → `EverydayExample`; `column_arithmetic` → `ColumnArithmeticWalkthrough` com `operation`, `left` e `right` do bloco; `formula` → `MathFormula` com `tex` do bloco e `display`; `pitfall` → `PitfallNote`; `media` → `LessonMedia`; `your_turn` → `YourTurn`. Confira: o comando do passo 12 passa.
14. `apps/web/src/features/lesson/completed-steps.test.tsx` (criar): `describe('CompletedSteps')` com `it('lists the summary of each completed step in order')`, `it('renders nothing before the first step is done')` e `it('has no accessibility violations')`. Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/completed-steps.test.tsx` falha.
15. `apps/web/src/features/lesson/completed-steps.tsx` (criar): `export function CompletedSteps({ blocks, upTo })`, que não renderiza nada com `upTo === 0` e, senão, uma `<section aria-label={t('completed.label')}>` com uma `<ol>` de `summarizeStep` de cada bloco anterior, com `CheckIcon`, texto `var(--text-muted)` e espaços dos tokens. Confira: o comando do passo 14 passa.
16. `apps/web/src/features/lesson/lesson-complete.tsx` (criar): `export function LessonComplete({ title, total })`, com `CircleCheckIcon` em `var(--success)`, o título `t('complete.title')` ("Lição concluída") e `t('complete.body', { total })`, e as ações "Voltar para Hoje" (`Link` para `/`) e "Ir para Estudar" (`Link` para `/study`). Confira: `pnpm --filter @synestia/web typecheck` termina com código 0.
17. `apps/web/src/features/lesson/lesson-page.test.tsx` (criar): com `renderScreen(<LessonPage />, { namespaces: ['lesson', 'column-arithmetic'], routePath: '/lessons/$lessonId', url: '/lessons/l1' })` e `mockFetch`, `describe('LessonPage')`:
   - `it('shows a skeleton while loading')`, `it('shows the error state with retry when the request fails')` e `it('shows the empty state when the lesson has no steps')` ("Esta lição ainda não tem passos", com link para `/study`).
   - `it('resumes at the saved step with the previous steps summarized')`: com o `GET .../progress` devolvendo `{ step_index: 3 }`, o `FocusHeader` mostra "4/9", e os 3 resumos aparecem acima (RF-20, CT-14).
   - `it('saves the progress on every step')`: cada avanço faz `PUT .../progress` com o índice do passo novo, até `step_index: 8` no último passo, e "Concluir a lição" não envia índice além dele, porque o servidor recusa `step_index` igual ou maior que o número de blocos (RF-20).
   - `it('only shows the next step after the check question is answered')`: "Responder" fica desabilitado sem escolha, e o passo seguinte não aparece antes da resposta (RF-30, CT-18).
   - `it('offers see again and move on after a wrong answer')`: errar mostra o porquê e os botões "Ver de novo este passo" e "Seguir"; "Ver de novo este passo" limpa a resposta no mesmo passo; errar de novo e "Seguir" avança (RF-31, CT-18).
   - `it('goes through all 8 block types and finishes')`: percorre a fixture inteira, respondendo certo, e chega a "Lição concluída" (CT-17).
   - `it('moves the focus to the new step')`: depois de "Continuar", o foco está na `section` do passo novo.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/lesson/lesson-page.test.tsx` falha.
18. `apps/web/src/features/lesson/lesson-page.tsx` (criar): `export function LessonPage()`, que lê `lessonId`, usa `useLesson`, `useLessonProgress`, `useSaveLessonProgress` e `useLessonFlow(blocks, savedIndex)` (o redutor só começa depois das duas consultas), e o `FocusLayout` da TASK-05 com `title` da lição, `position={{ current: index + 1, total }}`, `progress={{ value: index + 1, max: total, label: t('progressLabel') }}`, `hasPendingAnswer={choice !== null && !answered}` (RF-19), `onExit` navegando para `/` e a ação fixa em `action`. Corpo: `CompletedSteps` com `upTo={index}` e o `LessonStep`. Ação fixa (`Button size="lg"`): numa pergunta não respondida, "Responder" (`primary`, `block`, desabilitado sem escolha); depois de um erro, "Ver de novo este passo" (`secondary`) e "Seguir" (`primary`); nos demais, "Continuar" (`primary`, `block`), ou "Concluir a lição" no último. Cada avanço para outro passo chama o `PUT` com o índice novo e move o foco para a `section` do passo; uma falha no `PUT` mostra `Callout tone="warning" live="polite"` com `t('states.saveError')` e não trava a lição. Concluída, mostra `LessonComplete`. Carregando, erro e vazio pelo `ScreenState` da TASK-05, com `isEmpty={(lesson) => lesson.blocks.length === 0}` e `empty` com `states.emptyTitle`, `states.emptyBody` e um `Link` para `/study`. Arquivo abaixo de 200 linhas: a ação fixa fica num componente local `LessonActions` no mesmo arquivo. Confira: o comando do passo 17 passa.
19. `apps/web/src/i18n/pt-br/lesson.json` (criar): `stepPosition` ("Passo {current} de {total}"), `progressLabel` ("Progresso da lição"), `actions.answer` ("Responder"), `actions.continue` ("Continuar"), `actions.finish` ("Concluir a lição"), `actions.retry` ("Ver de novo este passo"), `actions.moveOn` ("Seguir"), `check.right` ("Isso!"), `check.wrong` ("Ainda não. Olha o porquê:"), `check.rightBadge` ("certa"), `check.yourBadge` ("sua"), `blocks.everyday` ("No dia a dia"), `blocks.yourTurn` ("Agora você"), `summary.arithmetic` ("Conta armada: {left} {operator} {right}"), `summary.formula` ("Fórmula do passo"), `completed.label` ("Passos anteriores"), `complete.title` ("Lição concluída"), `complete.body` ("Você fez os {total} passos. Os cartões desta lição entram na revisão."), `complete.backToToday` ("Voltar para Hoje"), `complete.study` ("Ir para Estudar"), `states.emptyTitle` ("Esta lição ainda não tem passos"), `states.emptyBody` ("O pacote importado não trouxe passos para ela. Escolha outra lição em Estudar."), `states.goToStudy` ("Ir para Estudar"), `states.saveError` ("Não foi possível salvar o progresso agora. Vamos tentar de novo no próximo passo."). Confira: `python3 -c "import json; json.load(open('apps/web/src/i18n/pt-br/lesson.json'))"` termina com código 0.
20. `apps/web/src/i18n/pt-br/index.ts` (alterar): registre o namespace `lesson`. `apps/web/src/app/routes.tsx` (alterar): acrescente `lessonRoute = createRoute({ getParentRoute: () => rootRoute, path: '/lessons/$lessonId', component: lazyRouteComponent(() => import('../features/lesson/lesson-page'), 'LessonPage') })` e inclua a rota nos filhos de `rootRoute`. Confira: `pnpm --filter @synestia/web typecheck` e `pnpm --filter @synestia/web exec vitest run src/app` terminam com código 0.
21. `apps/web/e2e/fixtures/lesson/` (criar): `lesson.json`, a lição "Divisão na chave" do protótipo em 9 blocos, nesta ordem: `everyday` (R$ 287 entre 11 amigos), `step` (armar a conta), `column_arithmetic` (`divide`, `287`, `11`), `check` ("O 11 cabe no 2?", Sim/Não, com o porquê), `check` ("Quantas vezes o 11 cabe no 28 sem passar?", 1/2/3), `pitfall` ("Atenção: o que sobra precisa ser menor que o divisor"), `formula` (`11 \times 26 + 1 = 287`), `media` (tabela da tabuada do 11 com legenda), `your_turn` (359 ÷ 12 com dois passos dados), e um arquivo `progress-<n>.json` (`{ "step_index": n }`) para cada `n` de 1 a 8, servido no `GET .../progress` (sem ele, o `GET .../progress` responde 404). Confira: `python3 -c "import json,glob; [json.load(open(f)) for f in glob.glob('apps/web/e2e/fixtures/lesson/*.json')]"` termina com código 0.
22. `apps/web/e2e/lesson.print.spec.ts` (criar): um `test` por print, com o nome do teste igual ao do arquivo, cada um chamando `preparePage(page, { width, theme })`, `mockApi(page, …)` com `lesson.json` no `GET /api/v1/lessons/l1`, a fixture de progresso do caso no `GET .../progress` e `204` no `PUT .../progress`, `page.goto('/lessons/l1')`, as ações do caso, `expectNoAxeViolations(page)`, a conferência `expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true)` e `savePrint(page, nome)`:
   - `licao-cotidiano-360` (360, claro, sem progresso, passo 1);
   - `licao-conta-armada-1280` (1280, claro, `progress-2.json`, dois cliques em "Próximo passo" da conta e a tabuada aberta);
   - `licao-pergunta-erro-360` (360, claro, `progress-4.json`, resposta "3" errada, com o porquê e os botões "Ver de novo este passo" e "Seguir");
   - `licao-armadilha-360-escuro` (360, escuro, `progress-5.json`);
   - `licao-formula-resumo-1280-escuro` (1280, escuro, `progress-6.json`, com os 6 resumos acima);
   - `licao-tabela-360` (360, claro, `progress-7.json`, a tabela rolando dentro da figura);
   - `licao-agora-voce-1280` (1280, claro, `progress-8.json`);
   - `licao-retomada-360` (360, claro, `progress-3.json`, aberta direto no passo 4 com "4/9", CT-14);
   - `licao-carregando-1280` (1280, claro, `GET` da lição com atraso no `mockApi`);
   - `licao-erro-servidor-360-escuro` (360, escuro, `GET` respondendo 500 no `mockApi`).
   Confira: `VOSTOK_EVIDENCE=$(mktemp -d) pnpm --filter @synestia/web exec playwright test e2e/lesson.print.spec.ts` passa e grava os dez PNG.
23. Rode a Verificação inteira e confira código de saída 0.
