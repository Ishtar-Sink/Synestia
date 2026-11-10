### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app src/features/content-import --reporter=verbose 2>&1 | grep -E '✓|×' | sed -E 's/ [0-9]+ ?ms$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web exec eslint src/app src/i18n`

### Verificação

```bash
# evidência: settings-tests.txt
pnpm --filter @synestia/web exec vitest run src/features/settings --reporter=verbose
pnpm --filter @synestia/web exec vitest run src/app src/features/content-import
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec eslint src/features/settings src/app src/i18n e2e/settings.print.spec.ts
```

### Evidências

- `settings-tests.txt` (automática, da verificação)
  - Título: Testes das Configurações passam
  - Prova: o tamanho do texto, o tema, o tempo de bloqueio, as sessões, a exportação, a exclusão da conta e o aviso de backup velho passam, sem violação de acessibilidade (RF-05, RF-07, RF-08, RF-64, RF-65, CT-35).
  - Trecho: as linhas `✓ changes the study text size and keeps it`, `✓ saves the theme in the browser`, `✓ saves the new lock time on the server`, `✓ ends another session`, `✓ links the JSON and CSV exports`, `✓ deletes the account and leaves the app` e `✓ warns about a stale backup`, e `Tests` sem `failed`.
  - Falha: uma linha com `×` ou `FAIL`.
  - Requer: `apps/web/src/features/settings/settings-screen.tsx`, `apps/web/src/features/settings/study-text-size.ts`
- `configuracoes-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-360-claro`
  - Título: Configurações completas a 360 px
  - Prova: no celular, as quatro seções cabem sem rolagem lateral: leitura, bloqueio e sessões, exportação e exclusão, importação e o aviso de backup velho (RF-05, RF-07, RF-08, RF-64, RF-65).
  - Trecho: "Tamanho do texto de estudo", "Bloquear depois de", "Esta sessão", "Exportar em JSON", "Excluir minha conta" e "O último backup tem 9 dias".
  - Falha: uma seção faltando, controles cortados ou rolagem lateral.
  - Requer: `apps/web/src/features/settings/settings-screen.tsx`, `apps/web/e2e/settings.print.spec.ts`
- `configuracoes-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-1280-escuro`
  - Título: Configurações a 1280 px no tema escuro
  - Prova: no computador e no tema escuro, a tela mantém a largura de leitura e o contraste, com o aviso de backup em tom de aviso, não de perigo (RF-64, RF-65).
  - Trecho: a coluna centrada e o `Callout` de aviso legível sobre o fundo escuro.
  - Falha: texto sem contraste, aviso em vermelho ou seções esticadas pela tela toda.
  - Requer: `apps/web/src/features/settings/settings-screen.tsx`, `apps/web/e2e/settings.print.spec.ts`
- `configuracoes-texto-grande-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-texto-grande-360-claro`
  - Título: Texto de estudo maior com A+
  - Prova: o nível "A+" aumenta só o texto de estudo da prévia, medido de 18 px para 21 px, sem mudar a navegação (RF-64, CT-35).
  - Trecho: "A+" selecionado, a prévia maior e o título da página no mesmo tamanho.
  - Falha: a prévia igual, o teste reprovando a medida, ou a página inteira aumentada.
  - Requer: `apps/web/src/features/settings/reading-section.tsx`, `apps/web/e2e/settings.print.spec.ts`
- `configuracoes-excluir-conta-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-excluir-conta-360-escuro`
  - Título: Confirmação da exclusão com senha e código
  - Prova: excluir a conta pede a senha e o código do autenticador, e explica que o histórico fica anonimizado (RF-08, RN-16).
  - Trecho: "Excluir a conta?", os campos "Senha" e "Código do aplicativo autenticador" e o botão de perigo.
  - Falha: exclusão sem confirmação, diálogo sem os campos ou cortado no celular.
  - Requer: `apps/web/src/features/settings/delete-account-dialog.tsx`, `apps/web/e2e/settings.print.spec.ts`
- `configuracoes-sem-backup-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-sem-backup-1280-claro`
  - Título: Aviso quando nunca houve backup
  - Prova: sem nenhum backup, a administração vê o aviso e o comando para fazer o primeiro (RF-65, RN-17).
  - Trecho: "Nenhum backup feito ainda" e `synestia-server backup --out <arquivo>`.
  - Falha: nenhum aviso ou "Último backup em" com data vazia.
  - Requer: `apps/web/src/features/settings/admin-section.tsx`, `apps/web/e2e/settings.print.spec.ts`
- `configuracoes-carregando-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-carregando-360-claro`
  - Título: Configurações carregando com skeleton
  - Prova: enquanto o perfil chega, a tela mostra o skeleton ([project/frontend-04]).
  - Trecho: os blocos do `Skeleton` no lugar das seções.
  - Falha: tela em branco ou controles sem valor.
  - Requer: `apps/web/src/features/settings/settings-screen.tsx`, `apps/web/e2e/settings.print.spec.ts`
- `configuracoes-erro-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/settings.print.spec.ts -g configuracoes-erro-1280-claro`
  - Título: Configurações com erro e tentar de novo
  - Prova: uma falha da API mostra o `ErrorState` com a ação de tentar de novo ([project/frontend-12]).
  - Trecho: o título do erro e o botão "Tentar de novo".
  - Falha: tela em branco ou erro técnico cru.
  - Requer: `apps/web/src/features/settings/settings-screen.tsx`, `apps/web/e2e/settings.print.spec.ts`
