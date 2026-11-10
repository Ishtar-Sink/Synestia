### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '^\s*(✓|×)' | sed -E 's/ [0-9.]+m?s$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
pnpm --filter @synestia/web lint
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec vitest run src/app
# evidência: catalog-unit.txt
pnpm --filter @synestia/web exec vitest run src/features/catalog --reporter=verbose
# evidência: catalog-e2e.txt
pnpm --filter @synestia/web exec playwright test e2e/catalog.spec.ts
```

### Evidências

- `catalog-unit.txt` (automática, da verificação)
  - Título: Testes de Estudar, do tópico e das faixas
  - Prova: Estudar lista temas e tópicos com a faixa de domínio, e o tópico lista as lições com o estado e as questões para praticar, com os estados vazio, carregando e erro (RF-27, RF-28, RF-68).
  - Trecho: as linhas `✓` de `shows the mastery band of each topic`, `shows Firme with three dots on`, `lists the lessons in order with their state`, `shows the practice card with the question count` e `shows the empty state with a link to import`, e `Tests` sem `failed`.
  - Falha: uma linha `×` ou o resumo com `failed`.
- `catalog-e2e.txt` (automática, da verificação)
  - Título: Estudar e tópico no navegador, com a troca de faixa
  - Prova: no Chromium, o tópico passa de Começando a Praticando e a Firme conforme o domínio calculado pelo servidor, e a navegação de Estudar ao tópico funciona por teclado (CT-16, RF-27, RF-28).
  - Trecho: as linhas `✓` de `shows the topic moving from starting to practicing to solid` e `opens a topic with lessons and practice`, e `passed` sem `failed`.
  - Falha: `✘` com a faixa esperada e a encontrada.
- `estudar-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g estudar-360-claro`
  - Requer: `apps/web/src/features/catalog/study-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Estudar a 360 px, tema claro
  - Prova: Estudar lista os temas e os tópicos com a faixa de domínio de cada um (RF-27).
  - Trecho: Matemática com três tópicos em Começando, Praticando e Firme, os pontos acesos conforme a faixa, e a barra inferior.
  - Falha: faixa só por cor, sem o nome, ou rolagem horizontal.
- `estudar-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g estudar-1280-escuro`
  - Requer: `apps/web/src/features/catalog/study-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Estudar a 1280 px, tema escuro
  - Prova: as faixas ficam legíveis no tema escuro e a tela usa a barra lateral (RF-27, RF-16).
  - Trecho: os dois temas com o swatch colorido e a coluna de tópicos, Estudar marcado na barra lateral.
  - Falha: pontos invisíveis no escuro ou violação de contraste.
- `estudar-vazio-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g estudar-vazio-360-escuro`
  - Requer: `apps/web/src/features/catalog/study-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Estudar sem conteúdo importado
  - Prova: sem pacote, a tela explica o porquê e leva à importação (RF-68).
  - Trecho: "Nenhum conteúdo por aqui ainda", a explicação e o link "Importar pacote".
  - Falha: lista vazia sem texto.
- `estudar-carregando-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g estudar-carregando-1280-claro`
  - Requer: `apps/web/src/features/catalog/study-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Estudar carregando com Skeleton
  - Prova: enquanto a lista não chega, a tela mostra o `Skeleton` (RF-68).
  - Trecho: as linhas do esqueleto sob o cabeçalho.
  - Falha: tela em branco ou spinner.
- `estudar-erro-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g estudar-erro-360-claro`
  - Requer: `apps/web/src/features/catalog/study-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Estudar com erro do servidor
  - Prova: uma falha do servidor mostra o erro com nova tentativa (RF-68).
  - Trecho: "Não foi possível carregar." e "Tentar de novo".
  - Falha: tela em branco ou sem o botão.
- `topico-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g topico-360-escuro`
  - Requer: `apps/web/src/features/catalog/topic-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Tópico a 360 px, tema escuro
  - Prova: o tópico mostra a faixa, as contagens, as lições com o estado e o atalho para praticar (RF-28).
  - Trecho: "Operações básicas", "Praticando", "4 lições · 12 questões · 18 cartões", os selos Concluída, Passo 3 de 8 e Não começada, e "Questões de Operações básicas".
  - Falha: lição sem estado ou selos cortados.
- `topico-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g topico-1280-claro`
  - Requer: `apps/web/src/features/catalog/topic-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Tópico a 1280 px, tema claro
  - Prova: o tópico segue o protótipo no computador, com o voltar para Estudar (RF-28).
  - Trecho: o link "Voltar para Estudar", a lista numerada de lições e a seção Praticar.
  - Falha: sem o voltar ou com Estudar desmarcado na barra lateral.
- `topico-sem-conteudo-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/catalog.print.spec.ts -g topico-sem-conteudo-360-claro`
  - Requer: `apps/web/src/features/catalog/topic-screen.tsx`, `apps/web/e2e/catalog.print.spec.ts`
  - Título: Tópico sem lições nem questões
  - Prova: um tópico sem conteúdo explica o que falta em vez de mostrar listas vazias (RF-68).
  - Trecho: "Este tópico ainda não tem lições." e "Este tópico ainda não tem questões para praticar.".
  - Falha: seções vazias sem texto.
