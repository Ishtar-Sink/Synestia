### Ler

- `vostok/work/specs/refined/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` (RF-35, RF-36, RF-37, CT-21, CT-22, CB-09, FA-08 e "Contratos e interfaces", trecho "Motor da conta armada")
- `apps/web/src/features/column-arithmetic/engine/index.ts` e `types.ts` (`planSteps`, `validateOperands`, `ArithmeticStep` com `divisor` e `quotient`, `GridCell` com `value`, `kind` e as marcas `underline`, `remainder`, `struck` e `comma_after`, `CellRef` e `InputProblemCode`, da TASK-03)
- `apps/web/src/i18n/pt-br/column-arithmetic.json` (frases `steps.*` e mensagens `errors.<code>` da TASK-03)
- `apps/web/src/app/routes.tsx` (`appLayoutRoute` e o padrão `lazyRouteComponent` das telas)
- `apps/web/src/test/render-screen.tsx` (`renderScreen`)
- `apps/web/e2e/support/print.ts` (`VIEWPORTS`, `preparePage`, `expectNoAxeViolations`, `savePrint`)
- `apps/web/e2e/support/mock-api.ts` (`mockApi`)
- `apps/web/e2e/app-shell.print.spec.ts` (padrão de um `test` por print)
- `docs/prototipo/index.html` (const `CA_STATES`, fn `columnArithmetic`, regras CSS `.ca`, `.ca-cell`, `.ca-div`, `.ca-quo`, e o trecho da tabuada em fn `viewLicao`)
- `docs/estudos/ESTUDO-002-interface-e-experiencia.md` (seções "Lição em passos" e "Conteúdo matemático")
- `../vega/src/disclosure/disclosure.types.ts`
- `../vega/src/callout/callout.types.ts`
- `../vega/src/button/button.tsx` (props `size` e `block`)
- `vostok/rules/project/frontend.md`
- `vostok/rules/project/pedagogy.md`
- `vostok/rules/project/language.md`
- `vostok/rules/project/testing.md`
- `vostok/rules/project/code-style.md`

### Mudar

- `apps/web/src/features/column-arithmetic/components/column-arithmetic.tsx` (criar): `ColumnArithmetic`, que desenha um `ArithmeticStep` no formato do papel, com o algarismo ativo destacado e o texto equivalente para leitor de tela (RF-35).
- `apps/web/src/features/column-arithmetic/components/column-arithmetic.module.css` (criar): grade de algarismos, chave da divisão, traço, destaque do ativo e do resto, só com tokens da Vega e com `prefers-reduced-motion`.
- `apps/web/src/features/column-arithmetic/components/column-arithmetic.test.tsx` (criar): testes do `ColumnArithmetic` (algarismo ativo, texto equivalente e axe).
- `apps/web/src/features/column-arithmetic/components/multiplication-table.tsx` (criar): `MultiplicationTable`, a tabuada do divisor num `Disclosure` fechado (RF-37).
- `apps/web/src/features/column-arithmetic/components/multiplication-table.test.tsx` (criar): testes da tabuada sob demanda.
- `apps/web/src/features/column-arithmetic/components/column-arithmetic-walkthrough.tsx` (criar): `ColumnArithmeticWalkthrough`, que calcula os passos com `planSteps` e os percorre com "Passo anterior" e "Próximo passo", anunciando cada um numa região viva (RF-35, CT-21).
- `apps/web/src/features/column-arithmetic/components/column-arithmetic-walkthrough.test.tsx` (criar): testes da navegação pelos passos com o leitor de tela emulado.
- `apps/web/src/features/column-arithmetic/practice/parse-arithmetic-input.ts` (criar): `parseArithmeticInput`, que separa o operador e os dois números da conta digitada e os confere com o `validateOperands` do motor, que recusa a divisão por zero (RF-36, CB-09).
- `apps/web/src/features/column-arithmetic/practice/parse-arithmetic-input.test.ts` (criar): testes da leitura da conta.
- `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx` (criar): tela "Treinar contas", com o campo da conta e os passos do motor (RF-36, FA-08).
- `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.test.tsx` (criar): testes da tela (CT-22, CB-09, estados).
- `apps/web/src/i18n/pt-br/column-arithmetic.json` (alterar): acrescenta ao namespace da TASK-03 os rótulos da tela, da navegação pelos passos e da tabuada.
- `apps/web/src/app/routes.tsx` (alterar): rota lazy `/arithmetic-practice`, filha de `appLayoutRoute`, para a `PracticeArithmeticPage`.
- `apps/web/e2e/column-arithmetic.print.spec.ts` (criar): prints da tela a 360 e 1280 px, nos temas claro e escuro, com axe e conferência de rolagem horizontal.

### Passos

1. `apps/web/src/features/column-arithmetic/practice/parse-arithmetic-input.test.ts` (criar): escreva os casos com `describe('parseArithmeticInput')`:
   - `it('parses a division with a decimal divisor')`: `'15 ÷ 2,5'` devolve `{ kind: 'ok', operation: 'divide', left: '15', right: '2,5' }`.
   - `it('accepts the alternative operator symbols')`: `'15 / 2,5'` e `'15 : 2,5'` dão `divide`; `'3,5 x 2,5'`, `'3,5 * 2,5'` e `'3,5 × 2,5'` dão `multiply`; `'1.036 + 287'` dá `add` com `left: '1.036'` (o número segue como foi digitado, no formato que o motor lê); `'1.000 - 287'` e `'1.000 − 287'` dão `subtract`.
   - `it('rejects division by zero')`: `'5 ÷ 0'` e `'5 ÷ 0,0'` devolvem `{ kind: 'error', code: 'division_by_zero' }`.
   - `it('passes on the engine input problems')`: `'2,5,1 + 1'` devolve `{ kind: 'error', code: 'invalid_number' }` e `'287 − 1.000'` devolve `{ kind: 'error', code: 'negative_result' }`.
   - `it('rejects an expression it cannot read')`: `''`, `'abc'`, `'5 ÷'` e `'5 ÷ 2 ÷ 3'` devolvem `{ kind: 'error', code: 'invalid_expression' }`.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/practice/parse-arithmetic-input.test.ts` falha porque o módulo ainda não existe.
2. `apps/web/src/features/column-arithmetic/practice/parse-arithmetic-input.ts` (criar): exporte `type ParsedArithmetic = { kind: 'ok'; operation: Operation; left: string; right: string } | { kind: 'error'; code: InputProblemCode | 'invalid_expression' }` e `function parseArithmeticInput(text: string): ParsedArithmetic`, importando `Operation`, `InputProblemCode` e `validateOperands` de `../engine`. Regras: tira os espaços das pontas; a expressão casa com `^([\d.,]+)\s*([÷/:×xX*+−-])\s*([\d.,]+)$` (senão, `invalid_expression`); o sinal vira a operação (`÷ / :` divide, `× x X *` multiply, `+` add, `− -` subtract); os dois números seguem sem mudança para `validateOperands(operation, left, right)`, e um problema devolvido vira `{ kind: 'error', code }`. Confira: o comando do passo 1 passa.
3. `apps/web/src/i18n/pt-br/column-arithmetic.json` (alterar): mantenha as chaves `steps.*` e `errors.*` da TASK-03 e acrescente `practice.title` ("Treinar contas"), `practice.description` ("Digite uma conta e veja o passo a passo, do jeito do papel."), `practice.inputLabel` ("Sua conta"), `practice.inputHelp` ("Por exemplo: 15 ÷ 2,5, 3,5 × 2,5, 1.036 + 287 ou 1.000 − 287."), `practice.submit` ("Montar a conta"), `practice.emptyTitle` ("Nenhuma conta ainda"), `practice.emptyDescription` ("Digite uma conta acima para ver cada passo, com o algarismo da vez em destaque."), `practice.divisionByZeroTitle` ("Não se divide por zero"), `practice.problemTitle` ("Não deu para montar essa conta"), `practice.invalidExpression` ("Use dois números e um sinal: ÷, ×, + ou −. A vírgula separa os decimais."), `walkthrough.previous` ("Passo anterior"), `walkthrough.next` ("Próximo passo"), `walkthrough.position` ("Passo {current} de {total}"), `walkthrough.figureLabel` ("Conta armada: {left} {operator} {right}"), `operator.divide` ("dividido por"), `operator.multiply` ("vezes"), `operator.add` ("mais"), `operator.subtract` ("menos"), `table.title` ("Não sei. Me mostra a tabuada do {factor}") e `table.row` ("{factor} × {multiplier} = {product}"). Confira: `python3 -c "import json; json.load(open('apps/web/src/i18n/pt-br/column-arithmetic.json'))"` termina com código 0, e `pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/engine` continua passando.
4. `apps/web/src/features/column-arithmetic/components/column-arithmetic.test.tsx` (criar): com `describe('ColumnArithmetic')`, usando o `planSteps('divide', '287', '11')` real:
   - `it('marks the active digits of the step')`: no passo em que o motor ativa o 28, as células ativas têm `data-active="true"` e as outras não.
   - `it('exposes the spoken text as the figure caption')`: `getByRole('figure', { name: 'Conta armada: 287 dividido por 11' })` existe, e a legenda (`figcaption`) traz a frase traduzida do `spoken_text_key` do passo, com os parâmetros trocados.
   - `it('hides the digit grid from assistive technology')`: a grade tem `aria-hidden="true"`.
   - `it('shows the divisor and the partial quotient on a division')`: o `step.divisor` e o `step.quotient` do passo aparecem na chave.
   - `it('draws the marks of each cell')`: as células com `underline`, `remainder`, `struck` e `comma_after` têm os atributos `data-underline`, `data-remainder`, `data-struck` e `data-comma-after`.
   - `it('has no accessibility violations')`: `expect(await axe(container)).toHaveNoViolations()`.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/components/column-arithmetic.test.tsx` falha porque o componente ainda não existe.
5. `apps/web/src/features/column-arithmetic/components/column-arithmetic.tsx` e `column-arithmetic.module.css` (criar): `export function ColumnArithmetic({ step, operation, left, right }: { step: ArithmeticStep; operation: Operation; left: string; right: string })`. Renderize `<figure aria-label={t('walkthrough.figureLabel', …)}>` com a grade (`aria-hidden="true"`, CSS grid com uma coluna por célula de `step.cells`, cada célula um `<span>` com `cell.value`, `data-kind={cell.kind}`, `data-active` quando a célula está em `step.active`, e `data-underline`, `data-remainder`, `data-struck` e `data-comma-after` pelas marcas), a chave com `step.divisor` e `step.quotient` quando `operation === 'divide'`, e `<figcaption>` visualmente oculto com `t(step.spoken_text_key, step.spoken_params)`. CSS: fonte `var(--font-body)` com `font-variant-numeric: tabular-nums`, tamanho `var(--font-size-xxl)`, fundo `var(--surface)`, borda `var(--border)`, raio `var(--radius-lg)`, espaços `var(--s3)` a `var(--s5)`, ativo em `var(--primary-soft)`/`var(--primary)`, resto em `var(--accent-soft)`/`var(--accent)`, chave e traço com `var(--text)` e `var(--text-muted)`, vírgula depois da célula marcada por `::after` com `content: ','`, transição do destaque com `var(--motion-fast)` e `var(--motion-ease-standard)`, desligada em `@media (prefers-reduced-motion: reduce)`; nenhum valor literal de cor, raio, espaço, fonte ou duração. Confira: o comando do passo 4 passa.
6. `apps/web/src/features/column-arithmetic/components/multiplication-table.test.tsx` (criar): com `describe('MultiplicationTable')`:
   - `it('starts closed and opens on demand')`: o resumo "Não sei. Me mostra a tabuada do 11" aparece e a linha "11 × 6 = 66" não está visível até o clique; depois do clique, as linhas de 11 × 1 a 11 × 10 aparecem.
   - `it('formats decimal factors in pt-BR')`: com `factor="2,5"`, a linha "2,5 × 4 = 10" aparece.
   - `it('has no accessibility violations')`.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/components/multiplication-table.test.tsx` falha porque o componente ainda não existe.
7. `apps/web/src/features/column-arithmetic/components/multiplication-table.tsx` (criar): `export function MultiplicationTable({ factor }: { factor: string })`, com o `Disclosure` da Vega (não controlado, `defaultOpen={false}`, ícone `LightbulbIcon`, título `t('table.title', { factor })`) e, dentro, uma lista `<ol>` com `t('table.row', …)` para os multiplicadores de 1 a 10, com o produto formatado por `Intl.NumberFormat('pt-BR')`. Confira: o comando do passo 6 passa.
8. `apps/web/src/features/column-arithmetic/components/column-arithmetic-walkthrough.test.tsx` (criar): com `describe('ColumnArithmeticWalkthrough')`, para `operation="divide" left="287" right="11"`:
   - `it('starts at the first step and disables previous')`: "Passo 1 de N" visível e o botão "Passo anterior" desabilitado.
   - `it('announces each step in a polite live region')`: ao clicar "Próximo passo", a região `role="status"` passa a ter a frase do passo 2; no último passo, "Próximo passo" fica desabilitado (CT-21).
   - `it('moves the highlight to the active digit of each step')`: o conjunto de células com `data-active="true"` muda a cada passo, igual ao `active` do motor.
   - `it('offers the divisor table only on a division')`: a tabuada do 11 aparece; com `operation="add"`, não aparece (RF-37).
   - `it('has no accessibility violations')`.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/components/column-arithmetic-walkthrough.test.tsx` falha porque o componente ainda não existe.
9. `apps/web/src/features/column-arithmetic/components/column-arithmetic-walkthrough.tsx` (criar): `export function ColumnArithmeticWalkthrough({ operation, left, right }: { operation: Operation; left: string; right: string })`. `useMemo(() => planSteps(operation, left, right), …)`, estado `index` (volta a 0 quando a conta muda), o `ColumnArithmetic` do passo atual, a posição `t('walkthrough.position')`, uma região `<p role="status" aria-live="polite">` com a frase do passo atual, os botões `Button` "Passo anterior" (`variant="secondary"`) e "Próximo passo" (`variant="primary"`), ambos `size="lg"` (48 px), desabilitados nas pontas, e o `MultiplicationTable` do `right` quando `operation === 'divide'`. Confira: o comando do passo 8 passa.
10. `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.test.tsx` (criar): com `describe('PracticeArithmeticPage')`, renderizando com `renderScreen(<PracticeArithmeticPage />, { namespaces: ['column-arithmetic'] })`:
   - `it('shows the empty state before any expression')`: o título "Nenhuma conta ainda" e a explicação aparecem.
   - `it('walks through 15 ÷ 2,5 with the engine steps')`: digitar `15 ÷ 2,5` em "Sua conta" e acionar "Montar a conta" mostra a figura "Conta armada: 15 dividido por 2,5" e "Passo 1 de N", com N igual ao tamanho de `planSteps('divide', '15', '2,5')` (CT-22, FA-08).
   - `it('explains division by zero without opening steps')`: digitar `5 ÷ 0` mostra o aviso "Não se divide por zero" em tom `info`, e não há nenhuma `figure` nem o botão "Próximo passo" (CT-22, CB-09).
   - `it('explains an expression it cannot read')`: digitar `abc` mostra "Não deu para montar essa conta" com a explicação do formato, e `287 − 1.000` mostra a mensagem `errors.negative_result` do motor.
   - `it('submits with the Enter key')`: digitar `208 ÷ 2` e Enter mostra os passos.
   - `it('has no accessibility violations')` no estado vazio e com os passos abertos.
   Confira: `pnpm --filter @synestia/web exec vitest run src/features/column-arithmetic/practice` falha porque a tela ainda não existe.
11. `apps/web/src/features/column-arithmetic/practice/practice-arithmetic-page.tsx` (criar): `export function PracticeArithmeticPage()`, com `PageHeader` (título e descrição do namespace), um `<form>` com `TextField` (rótulo "Sua conta", ajuda com os exemplos, `inputMode="text"`) e `Button` "Montar a conta" (`variant="primary"`), que no envio chama `parseArithmeticInput` e guarda o resultado no estado. Sem resultado: o `EmptyState` da Vega com `practice.emptyTitle`/`practice.emptyDescription`. `division_by_zero`: `Callout tone="info" live="polite"` com `practice.divisionByZeroTitle` e `t('errors.division_by_zero')` da TASK-03. Os outros códigos do motor: `Callout tone="neutral" live="polite"` com `practice.problemTitle` e `t('errors.<code>')`. `invalid_expression`: o mesmo `Callout` neutro com `practice.invalidExpression`. `ok`: `ColumnArithmeticWalkthrough` com a conta lida. Nada em `danger` (RN-14). Confira: o comando do passo 10 passa.
12. `apps/web/src/app/routes.tsx` (alterar): acrescente `arithmeticPracticeRoute = createRoute({ getParentRoute: () => appLayoutRoute, path: '/arithmetic-practice', component: lazyRouteComponent(() => import('../features/column-arithmetic/practice/practice-arithmetic-page'), 'PracticeArithmeticPage'), pendingComponent: () => <LoadingState label={t('states.loading')} rows={3} />, pendingMs: 0 })`, com o `LoadingState` da Vega e o texto do namespace `common`, e inclua a rota nos filhos de `appLayoutRoute`. Confira: `pnpm --filter @synestia/web typecheck` e `pnpm --filter @synestia/web exec vitest run src/app` terminam com código 0.
13. `apps/web/e2e/column-arithmetic.print.spec.ts` (criar): um `test` por print, com o nome do teste igual ao do arquivo, cada um chamando `preparePage(page, { width, theme })`, `mockApi(page, {})` (só as rotas da casca, que o `mockApi` já responde), `page.goto('/arithmetic-practice')`, as ações do caso, `expectNoAxeViolations(page)`, a conferência `expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true)` e `savePrint(page, nome)`:
   - `treinar-contas-vazio-360` (360, claro, sem conta);
   - `treinar-contas-passos-360` (360, claro, `15 ÷ 2,5`, dois cliques em "Próximo passo" e a tabuada aberta);
   - `treinar-contas-passos-1280-escuro` (1280, escuro, `208 ÷ 2` até o passo do zero intermediário);
   - `treinar-contas-divisao-por-zero-1280` (1280, claro, `5 ÷ 0`);
   - `treinar-contas-carregando-360` (360, escuro, com `page.route('**/practice-arithmetic-page*', …)` retendo o módulo da tela, para mostrar o `pendingComponent`).
   Confira: `VOSTOK_EVIDENCE=$(mktemp -d) pnpm --filter @synestia/web exec playwright test e2e/column-arithmetic.print.spec.ts` passa e grava os cinco PNG.
14. Rode a Verificação inteira e confira código de saída 0.
