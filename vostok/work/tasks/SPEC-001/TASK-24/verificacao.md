### Baseline

- `cargo test -p synestia-server --test essays_drafts 2>&1 | grep '^test ' | sort`
- `cargo test -p synestia-server --test content_catalog 2>&1 | grep '^test ' | sort`
- `cargo clippy -p synestia-server --all-targets -- -D warnings`
- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ ?ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web exec eslint src/app src/i18n`

### Verificação

```bash
# evidência: essay-prompts-api.txt
cargo test -p synestia-server --test essays_prompts
cargo test -p synestia-server --test essays_drafts
cargo clippy -p synestia-server --all-targets -- -D warnings
# evidência: essay-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/essay --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec eslint src/features/essay src/app src/i18n e2e/essay.print.spec.ts
```

### Evidências

- `essay-prompts-api.txt` (automática, da verificação)
  - Título: API entrega as propostas de redação
  - Prova: as novas rotas devolvem as propostas do pacote com os limites de linhas e os textos de apoio, só com sessão, base do contador do editor (RF-61).
  - Trecho: as linhas `test lists_the_essay_prompts_of_the_package ... ok`, `test returns_the_essay_prompt_with_support_texts ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `404` na proposta existente.
  - Requer: `apps/server/src/essays/interface/prompt_handlers.rs`, `apps/server/tests/essays_prompts.rs`
- `essay-tests.txt` (automática, da verificação)
  - Título: Testes do editor de redação passam
  - Prova: a estimativa de linhas, o aviso neutro fora do limite, o esqueleto, o salvamento a cada pausa e o rascunho mantido depois de recarregar passam, sem violação de acessibilidade (RF-61, RF-62, RF-63, CT-34, CB-17).
  - Trecho: as linhas `✓ estimates about 20 lines for 220 words at 11 per line`, `✓ warns neutrally below 18 and above 30 lines without blocking the save`, `✓ toggles the four paragraph skeleton`, `✓ saves after a pause of 1.5 s without typing` e `✓ keeps the draft after reloading the page`, e `Tests` sem `failed`.
  - Falha: uma linha com `×` ou `FAIL`.
  - Requer: `apps/web/src/features/essay/essay-page.tsx`, `apps/web/src/features/essay/line-estimate.ts`
- `redacao-editor-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-editor-360-claro`
  - Título: Editor com contador e esqueleto a 360 px
  - Prova: no celular, a proposta, o esqueleto de 4 parágrafos, o texto com "≈ 20 de 18–30 linhas" e as palavras por linha cabem sem rolagem lateral (RF-61, RF-62, CT-34).
  - Trecho: "≈ 20 de 18–30 linhas", os 4 parágrafos do esqueleto e "Rascunho salvo".
  - Falha: contador ausente ou errado, esqueleto cortado ou rolagem lateral.
  - Requer: `apps/web/src/features/essay/essay-editor.tsx`, `apps/web/e2e/essay.print.spec.ts`
- `redacao-editor-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-editor-1280-escuro`
  - Título: Editor a 1280 px com o esqueleto ao lado
  - Prova: no computador e no tema escuro, o esqueleto fica ao lado do texto, com contraste e largura de leitura (RF-62).
  - Trecho: duas colunas, esqueleto e texto, legíveis sobre o fundo escuro.
  - Falha: esqueleto em cima do texto, texto sem contraste ou campo esticado pela tela toda.
  - Requer: `apps/web/src/features/essay/essay-editor.tsx`, `apps/web/e2e/essay.print.spec.ts`
- `redacao-recarregada-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-recarregada-360-claro`
  - Título: Rascunho mantido depois de recarregar
  - Prova: o texto digitado é salvo na pausa e volta igual depois de recarregar a página (RF-63, CT-34).
  - Trecho: o mesmo texto no campo e "≈ 20 de 18–30 linhas" depois do `reload`.
  - Falha: campo vazio depois de recarregar ou o teste falhando no `PUT` esperado.
  - Requer: `apps/web/src/features/essay/essay-page.tsx`, `apps/web/e2e/essay.print.spec.ts`
- `redacao-abaixo-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-abaixo-360-escuro`
  - Título: Aviso neutro abaixo do mínimo de linhas
  - Prova: abaixo de 18 linhas, o contador avisa em tom neutro, sem marcar o campo como erro e sem bloquear o salvamento (CB-17).
  - Trecho: "abaixo do mínimo da proposta" no contador, sem borda ou texto de erro, e "Rascunho salvo".
  - Falha: o campo em vermelho, mensagem de erro ou o salvamento parado.
  - Requer: `apps/web/src/features/essay/essay-editor.tsx`, `apps/web/e2e/essay.print.spec.ts`
- `redacao-lista-vazia-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-lista-vazia-360-claro`
  - Título: Redação sem propostas importadas
  - Prova: sem proposta no pacote, a tela explica o estado e oferece o caminho ([project/frontend-12]).
  - Trecho: "Nenhuma proposta de redação ainda" e o botão "Voltar para Hoje".
  - Falha: tela em branco.
  - Requer: `apps/web/src/features/essay/essay-list.tsx`, `apps/web/e2e/essay.print.spec.ts`
- `redacao-carregando-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-carregando-360-claro`
  - Título: Editor carregando com skeleton
  - Prova: enquanto a proposta e o rascunho chegam, a tela mostra o skeleton ([project/frontend-04]).
  - Trecho: os blocos do `Skeleton` no lugar da proposta e do campo.
  - Falha: tela em branco ou campo vazio editável antes de carregar o rascunho.
  - Requer: `apps/web/src/features/essay/essay-page.tsx`, `apps/web/e2e/essay.print.spec.ts`
- `redacao-erro-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/essay.print.spec.ts -g redacao-erro-1280-claro`
  - Título: Editor com erro e tentar de novo
  - Prova: uma falha da API mostra o `ErrorState` com a ação de tentar de novo ([project/frontend-12]).
  - Trecho: o título do erro e o botão "Tentar de novo".
  - Falha: tela em branco ou erro técnico cru.
  - Requer: `apps/web/src/features/essay/essay-page.tsx`, `apps/web/e2e/essay.print.spec.ts`
