### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '^\s*(✓|×)' | sed -E 's/ [0-9.]+m?s$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
pnpm --filter @synestia/web lint
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec vitest run src/app
# evidência: content-import-unit.txt
pnpm --filter @synestia/web exec vitest run src/features/content-import --reporter=verbose
# evidência: content-import-e2e.txt
pnpm --filter @synestia/web exec playwright test e2e/content-import.spec.ts
```

### Evidências

- `content-import-unit.txt` (automática, da verificação)
  - Título: Testes do envio, das etapas e do relatório
  - Prova: o envio mostra o progresso por etapa, o pacote válido mostra o resumo das sete contagens e o inválido lista cada item com caminho e motivo, sem `danger` (RF-11, RF-12).
  - Trecho: as linhas `✓` de `reports upload progress in bytes`, `shows the processing stage as indeterminate after the upload`, `summarizes themes, topics, lessons, questions, cards, prompts and mock exams`, `lists each invalid item with its path and reason` e `never uses the danger tone for a rejected package`, e `Tests` sem `failed`.
  - Falha: uma linha `×` ou o resumo com `failed`.
- `content-import-e2e.txt` (automática, da verificação)
  - Título: Importação válida, inválida e duplicada no navegador
  - Prova: no Chromium, escolher um `.zip` leva ao resumo, um pacote com problemas mostra a lista de erros e "Nada foi importado.", e o duplicado é explicado (RF-11, RF-12, FA-02, CB-05).
  - Trecho: as linhas `✓` de `imports a valid package and shows the summary`, `refuses an invalid package with the path and reason of each item` e `refuses a duplicate package`, e `passed` sem `failed`.
  - Falha: `✘` com o estado em que a tela parou.
- `importar-vazio-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-vazio-360-claro`
  - Requer: `apps/web/src/features/content-import/import-screen.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Importação antes de escolher o arquivo
  - Prova: o estado vazio explica o que é um pacote e o que acontece se houver erro, com o botão de escolher ([project/frontend-12]).
  - Trecho: "Importar pacote de conteúdo", o texto de apoio e "Escolher o pacote (.zip)" na largura da tela.
  - Falha: tela sem explicação ou o botão fora dos 360 px.
- `importar-progresso-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-progresso-360-escuro`
  - Requer: `apps/web/src/features/content-import/import-progress.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Progresso da importação por etapa
  - Prova: a importação mostra a etapa atual e a barra de progresso enquanto o servidor valida e grava (RF-12, [project/frontend-04]).
  - Trecho: "matematica-basica.zip", a etapa 1 concluída, "Etapa 2 de 2: Validando e gravando o pacote" e a barra em movimento.
  - Falha: tela parada sem barra ou sem a etapa escrita.
- `importar-resumo-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-resumo-1280-claro`
  - Requer: `apps/web/src/features/content-import/import-report.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Resumo do pacote importado
  - Prova: no fim, o resumo traz temas, tópicos, lições, questões, cartões, propostas e simulados (RF-12).
  - Trecho: "Pacote importado: Matemática básica", "1.240 questões" e os botões "Ir para Estudar" e "Importar outro pacote".
  - Falha: contagem faltando ou número sem separador de milhar.
- `importar-erros-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-erros-1280-escuro`
  - Requer: `apps/web/src/features/content-import/import-report.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Pacote recusado com a lista de erros
  - Prova: um pacote com problemas é recusado inteiro, com o caminho e o motivo de cada item (RF-11).
  - Trecho: "O pacote tem 3 problemas. Nada foi importado." e os três itens com o caminho em código.
  - Falha: lista sem caminho, código cru do motivo ou aviso em vermelho.
- `importar-erros-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-erros-360-claro`
  - Requer: `apps/web/src/features/content-import/import-report.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Lista de erros a 360 px
  - Prova: a lista de erros cabe no celular, com caminhos longos quebrando dentro da linha (RF-11).
  - Trecho: os três itens legíveis, sem rolagem horizontal, e "Escolher outro arquivo".
  - Falha: caminho estourando a largura da tela.
- `importar-duplicado-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-duplicado-360-escuro`
  - Requer: `apps/web/src/features/content-import/import-report.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Pacote já importado
  - Prova: a mesma versão importada de novo é recusada com uma explicação, sem gravar nada (CB-05).
  - Trecho: "Este pacote, nesta versão, já foi importado." num aviso neutro.
  - Falha: `package_duplicate` cru na tela.
- `importar-falha-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/content-import.print.spec.ts -g importar-falha-1280-claro`
  - Requer: `apps/web/src/features/content-import/import-screen.tsx`, `apps/web/e2e/content-import.print.spec.ts`
  - Título: Falha do servidor na importação
  - Prova: uma falha do servidor mostra o estado de erro com nova tentativa (RF-68).
  - Trecho: "Não foi possível carregar." e "Tentar de novo".
  - Falha: tela em branco ou sem a nova tentativa.
