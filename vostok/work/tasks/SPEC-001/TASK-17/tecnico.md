<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Camada de apresentação sobre o motor `planSteps` da TASK-03 (`apps/web/src/features/column-arithmetic/engine/`), que não muda. Três componentes em `components/`: `ColumnArithmetic` (desenha um `ArithmeticStep`), `MultiplicationTable` (tabuada sob demanda) e `ColumnArithmeticWalkthrough` (percorre os passos e os anuncia). Em `practice/`, a leitura da conta digitada (`parseArithmeticInput`, função pura) e a tela "Treinar contas". A lição em passos (TASK-16) usa o `ColumnArithmeticWalkthrough` no bloco `column_arithmetic`.

**Decisões:**
- **Texto equivalente na legenda da figura**, com a grade `aria-hidden`, e uma região `aria-live="polite"` só no `ColumnArithmeticWalkthrough`. Assim a lição pode mostrar um passo fixo sem anunciar nada, e a navegação anuncia cada passo (RF-35, CT-21). Descartado: ler a grade célula por célula, que soa como uma lista de algarismos sem sentido.
- **As frases faladas são as da TASK-03** (`steps.*` no namespace `column-arithmetic`, já registrado por ela e conferido pelo teste do motor); esta tarefa só acrescenta ao mesmo arquivo os rótulos da tela ([project/language-06]), sem registrar outro namespace.
- **Entrada validada pelo próprio motor:** `parseArithmeticInput` só separa o sinal e os dois números e chama `validateOperands` da TASK-03, que lê o formato pt-br (`1.036`, `2,5`) e devolve `division_by_zero`, `invalid_number`, `negative_result` e os demais códigos. Assim a tela e o motor nunca divergem sobre o que é uma conta válida, e o CB-09 é tratado antes de `planSteps`, sem abrir passos.
- **Divisão por zero em `Callout` `info`**, com título próprio e a mensagem `errors.division_by_zero` do motor; os outros problemas em `neutral`. Nunca `danger` (RN-14, [project/pedagogy-05]). Sinais aceitos: `÷ / :`, `× x *`, `+`, `− -`.
- **Sem fonte mono:** a Vega 0.3.0 não tem token de fonte de largura fixa. A grade usa `var(--font-body)` com `tabular-nums` (algarismos de largura igual) e uma coluna de grade por célula, para não criar fonte literal (RNF-05, [project/code-style-06]). Um token mono pode ser pedido à Vega num KT futuro.
- **Rota `/arithmetic-practice` dentro do `AppShell`** (filha de `appLayoutRoute`), fora do modo foco: o RF-18 lista só lição, questão, revisão, simulado e redação. O caminho em inglês segue as rotas da TASK-05 (`/study`, `/review`).
- **Estados:** a tela não consulta a API, então não usa o `ScreenState` da TASK-05. O carregando é o `pendingComponent` da rota lazy (`LoadingState` da Vega), o vazio é o `EmptyState` antes da primeira conta, e os "erros" são os avisos de conta não entendida e de divisão por zero.

**Riscos.** A tela depende dos tipos públicos do motor (`GridCell`, `ArithmeticStep`, `InputProblemCode`); uma mudança neles quebra o typecheck aqui. O arquivo `column-arithmetic.json` é criado pela TASK-03 e alterado aqui: as chaves novas ficam fora de `steps` e `errors`, para não colidir.

**Referências da spec.** RF-35, RF-36, RF-37, CT-21, CT-22, CB-09, FA-08, RN-14, RNF-01, RNF-02, RNF-05, RNF-07; decisão 2 (motor nas lições e no "Treinar contas"); "Contratos e interfaces", motor da conta armada; ESTUDO-002, "Conteúdo matemático".

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, alterado também pelas telas da onda 4 (TASK-07 e TASK-09): o Coordenador as executa em sequência nesse arquivo.
