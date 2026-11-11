<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** A feature `apps/web/src/features/math-formula/` entrega duas peças: `MathFormula` (uma fórmula TeX renderizada pelo KaTeX em HTML e MathML) e `MathProse` (o `Prose` da Vega com `remark-math`, que troca `$...$` e `$$...$$` por `MathFormula`). O KaTeX e o CSS dele entram por `import()` dentro de `loadKatex()`, chamado só quando um `MathFormula` monta: uma lição sem fórmula usa o `MathProse` e nunca baixa o KaTeX (RF-38, CT-23, [project/frontend-03]). As fontes do KaTeX são empacotadas pelo Vite a partir do CSS, servidas pelo próprio app.

**Decisões:**
- **`katex.render` num `useLayoutEffect`**, e não `renderToString` com `dangerouslySetInnerHTML`: o HTML do KaTeX depende de `style` inline, que a CSP sem inline (RNF-09) bloqueia quando vem como marcação; o `render` monta o DOM e aplica os estilos pelo CSSOM, que a CSP permite.
- **Classes `language-math-inline` e `language-math-display`** por um plugin remark próprio, porque o `PROSE_SCHEMA` da Vega só deixa passar `className` com `language-*` em `code`; as classes `math-inline` e `math-display` do `remark-math` seriam removidas. Descartado pedir à Vega para ampliar o schema ([project/stack-07]): o `Prose` já prevê a extensão por `remarkPlugins` e `components`.
- **Percurso próprio da árvore** no plugin, sem `unist-util-visit`: são dois tipos de nó, e uma dependência a mais pede justificativa ([project/stack-11]).
- **`use()` com `Suspense` e um limite de erro**: enquanto carrega e se o chunk falhar, aparece o TeX em fonte monoespaçada, que ainda se lê; nada de `danger` (RN-14).
- **`throwOnError: false`** com `errorColor: 'var(--text-muted)'`, `trust: false`, `maxSize` e `maxExpand`: TeX vindo de pacote de terceiros não derruba a tela nem executa comandos perigosos.
- **Rota `/__preview/math/$sample`** só em desenvolvimento, porque a lição (TASK-16) e a questão (TASK-19) vêm depois; o e2e do CT-23 roda sobre ela.
- **Exemplos em `math-preview-samples.ts`**, fora do i18n: são conteúdo simulado de pacote, e as chaves `{}` do TeX colidem com a sintaxe ICU dos arquivos de tradução.
- Descartada a conversão do LaTeX em MathML no servidor (`math-core`), como registra o ESTUDO-002: o MathML Core ainda tem lacunas em expressões complexas.

**Dependências novas** ([project/stack-11]): `katex` 0.19 (MIT, renderização das fórmulas, com tipos próprios) e `remark-math` 6 (MIT, sintaxe `$` e `$$` para o `Prose`).

**Riscos.** A estrutura dos nós do `remark-math` (`data.hProperties` em `inlineMath`, `data.hChildren` em `math`) é detalhe de implementação do `mdast-util-math`; o teste `keeps the classes after the Vega sanitize schema` quebra se ela mudar numa atualização. As fontes do KaTeX somam cerca de 300 KB, baixadas só nas telas com fórmula.

**Referências da spec.** RF-38, CT-23, RNF-03, RNF-09, RN-14, CA-11; "Componentes afetados" (`apps/web/src/features/math-formula/`).

**Arquivos em comum com a onda.** `apps/web/package.json`, que a TASK-03 (mesma onda 3) também pode alterar se precisar de dependência; o `pnpm install` de uma deve rodar depois do da outra. `apps/web/src/app/preview-routes.tsx` só é alterado por esta tarefa na onda 3. As demais tarefas da onda (TASK-06, TASK-08, TASK-14 e TASK-26) não tocam em `apps/web`.

**O que mudou na execução.**
- Os 13 arquivos são os do plano: `apps/web/package.json` (2 linhas em `dependencies`), `apps/web/src/app/preview-routes.tsx` (44 inserções e 2 remoções) e 11 arquivos novos, 9 em `apps/web/src/features/math-formula/` e 2 specs de e2e. O registro não traz desvio em relação ao plano.
- A evidência `entry-without-katex.txt` mudou de procedimento (ajuste 1 do histórico). Agora o build e o `check-entry-budget.mjs` com `--forbid-text 'KaTeX parse error'` rodam num comando só, e a saída traz `budget: ok` e `forbidden text absent`.
- As evidências foram geradas durante a execução e conferidas pelo usuário; o registro guarda o sha256 de cada uma.

**Como foi verificado.**
- Testes unitários: 13 passam em 3 arquivos (`remark-math-class-names`, `math-formula` e `math-prose`).
- E2E (`math-formula.spec.ts`): 3 passam. Cobrem o carregamento só na tela com fórmula, o MathML e a rolagem a 360 px.
- Prints: 3 PNG gravados (`formula-360-claro`, `formula-1280-escuro` e `formula-invalida-360-escuro`).
- Orçamento: o script mediu 142,9 KB na primeira tela, contra o limite de 170 KB. O chunk do KaTeX tem 259,38 KB (77,78 KB em gzip) e fica fora dela.
- Regressão: os 3 comandos do baseline rodaram de novo, com código de saída 0. A Verificação não teve falhas.

**Pontos de atenção.**
- O título do `FocusHeader` da Vega não define cor e fica quase invisível no tema escuro. Os prints escuros tiram o `h1` do axe por causa disso. O defeito foi pedido à Vega em `docs/kt/KT-003-vega-ajustes-do-shell.md` (defeito 4). Depois da correção, conferir os prints escuros.
- A estrutura dos nós do `remark-math` (`data.hProperties` e `data.hChildren`) é detalhe do `mdast-util-math`. O teste `keeps the classes after the Vega sanitize schema` quebra se ela mudar numa atualização.
- O plugin de classes existe porque o `PROSE_SCHEMA` da Vega só aceita `language-*` em `code`. Se a Vega mudar esse schema, o plugin precisa ser revisto.
- O chunk `math-prose` (178,17 KB, 53,82 KB em gzip) é separado do `index`, a entrada do app.
- As rotas `/__preview/math/*` existem só em desenvolvimento, e o e2e e os prints dependem delas. Quando as telas de lição (TASK-16) e questão (TASK-19) existirem, avaliar se o e2e passa a usá-las.
