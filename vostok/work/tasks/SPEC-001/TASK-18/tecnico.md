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
