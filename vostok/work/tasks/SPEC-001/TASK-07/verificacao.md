### Baseline

- `pnpm --filter @synestia/web exec vitest run src/app --reporter=verbose 2>&1 | grep -E '^\s*(✓|×)' | sed -E 's/ [0-9.]+m?s$//' | sort`
- `pnpm --filter @synestia/web typecheck`
- `pnpm --filter @synestia/web lint`

### Verificação

```bash
cargo test -p synestia-server --test openapi_refs
pnpm install
pnpm --filter @synestia/web lint
pnpm --filter @synestia/web typecheck
pnpm --filter @synestia/web exec vitest run src/app
# evidência: onboarding-unit.txt
pnpm --filter @synestia/web exec vitest run src/features/onboarding --reporter=verbose
# evidência: onboarding-e2e.txt
pnpm --filter @synestia/web exec playwright test e2e/onboarding.spec.ts
pnpm --filter @synestia/web exec playwright test e2e/app-shell.spec.ts
```

### Evidências

- `onboarding-unit.txt` (automática, da verificação)
  - Título: Testes do cadastro, do TOTP, do login e da data
  - Prova: as telas de primeiro acesso criam a conta, configuram o TOTP, entram com e-mail, senha e código e definem, mudam, removem ou pulam a data-alvo, com os estados e o axe (RF-01, RF-02, RF-03, RF-09, CT-08).
  - Trecho: as linhas `✓` de `creates the admin account with name, email and password`, `redirects to TOTP setup without 2FA`, `confirms the code and shows the recovery codes`, `signs in with email, password and TOTP code`, `changes an existing date` e `removes the date`, e `Tests` sem `failed`.
  - Falha: uma linha `×` ou o resumo com `failed`.
- `onboarding-e2e.txt` (automática, da verificação)
  - Título: Primeiro acesso e login no navegador
  - Prova: no Chromium, uma instância sem conta leva ao cadastro, depois ao TOTP, à data-alvo e a Hoje; sem sessão, leva ao login com TOTP (RF-01, RF-02, RF-03, RF-09, [project/testing-04]).
  - Trecho: as linhas `✓` de `first access creates the account, configures TOTP and sets the target date` e `signs in with email, password and TOTP code`, e `passed` sem `failed`.
  - Falha: `✘` com a URL em que o fluxo parou.
- `cadastro-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g cadastro-360-claro`
  - Requer: `apps/web/src/features/onboarding/setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Cadastro a 360 px, tema claro
  - Prova: o primeiro acesso pede nome, e-mail e senha da conta de administração, no passo 1 de 3 (RF-01).
  - Trecho: "Boas-vindas ao Synestia", "Passo 1 de 3", os três campos e "Criar a conta" na largura do cartão.
  - Falha: campos cortados, rolagem horizontal ou violação de axe.
- `cadastro-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g cadastro-1280-escuro`
  - Requer: `apps/web/src/features/onboarding/setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Cadastro a 1280 px, tema escuro
  - Prova: o cartão do cadastro fica centrado e legível no tema escuro (RF-01).
  - Trecho: o cartão centrado com a marca, o indicador de passos e o rodapé com o código-fonte.
  - Falha: cartão esticado na largura toda ou violação de contraste.
- `cadastro-erro-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g cadastro-erro-360-escuro`
  - Requer: `apps/web/src/features/onboarding/setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Cadastro recusado numa instância com conta
  - Prova: uma segunda conta é recusada com mensagem neutra e o caminho para entrar (RF-01, CB-01).
  - Trecho: "Esta instância já tem uma conta. Entre com ela." num aviso neutro, com o link para entrar.
  - Falha: `setup_already_done` cru na tela ou o aviso em vermelho.
- `totp-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g totp-1280-claro`
  - Requer: `apps/web/src/features/onboarding/totp-setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Configuração do TOTP com QR code
  - Prova: o 2FA por TOTP é pedido antes de liberar o estudo, com QR code, chave manual e campo do código (RF-02).
  - Trecho: o QR code nítido, a chave `JBSWY3DPEHPK3PXP` e o campo "Código de 6 números".
  - Falha: QR code ausente, borrado ou sem nome acessível.
- `totp-carregando-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g totp-carregando-360-claro`
  - Requer: `apps/web/src/features/onboarding/totp-setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: TOTP carregando com Skeleton
  - Prova: enquanto a chave não chega, a tela mostra o `Skeleton` ([project/frontend-04]).
  - Trecho: as linhas do esqueleto no lugar do QR code.
  - Falha: tela em branco ou spinner.
- `totp-falha-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g totp-falha-360-escuro`
  - Requer: `apps/web/src/features/onboarding/totp-setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: TOTP com erro do servidor
  - Prova: uma falha do servidor mostra o `ErrorState` com nova tentativa (RF-68).
  - Trecho: "Não foi possível carregar." e "Tentar de novo".
  - Falha: tela em branco ou o erro sem botão.
- `recuperacao-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g recuperacao-1280-escuro`
  - Requer: `apps/web/src/features/onboarding/totp-setup-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Códigos de recuperação depois do TOTP
  - Prova: confirmado o código, a tela mostra os códigos de recuperação antes de seguir (RF-02).
  - Trecho: os 8 códigos num aviso informativo e o botão "Já guardei, continuar".
  - Falha: a tela segue sem mostrar os códigos.
- `login-360-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g login-360-escuro`
  - Requer: `apps/web/src/features/onboarding/sign-in-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Login a 360 px, tema escuro
  - Prova: o login pede e-mail, senha e o código TOTP (RF-03).
  - Trecho: "Entrar no Synestia", os três campos e o botão "Entrar".
  - Falha: campo do código ausente ou violação de axe.
- `login-recusado-1280-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g login-recusado-1280-claro`
  - Requer: `apps/web/src/features/onboarding/sign-in-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Login recusado com mensagem única
  - Prova: credencial errada mostra a mesma mensagem, sem dizer se a conta existe (RF-03, CB-02).
  - Trecho: "E-mail, senha ou código não conferem." num aviso neutro.
  - Falha: mensagem que diz que a conta não existe ou o aviso em vermelho.
- `data-alvo-360-claro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g data-alvo-360-claro`
  - Requer: `apps/web/src/features/onboarding/target-date-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Data-alvo no primeiro acesso
  - Prova: a data-alvo é opcional, com o nome da prova e a opção de pular (RF-09, CT-08).
  - Trecho: "Tem uma prova marcada?", "Passo 3 de 3", o campo de data, "Qual prova", "Continuar" e "Não tenho data".
  - Falha: sem a opção de pular ou violação de axe.
- `data-alvo-edicao-1280-escuro.png` (print): `pnpm --filter @synestia/web exec playwright test e2e/onboarding.print.spec.ts -g data-alvo-edicao-1280-escuro`
  - Requer: `apps/web/src/features/onboarding/target-date-screen.tsx`, `apps/web/e2e/onboarding.print.spec.ts`
  - Título: Data-alvo em edição, com remover
  - Prova: a data salva pode ser mudada ou removida a qualquer momento (RF-09, CT-08).
  - Trecho: o campo com 06/12/2026, "IFRS 2027/1", "Salvar" e "Remover a data".
  - Falha: o formulário vazio com a data salva, ou sem o botão de remover.
