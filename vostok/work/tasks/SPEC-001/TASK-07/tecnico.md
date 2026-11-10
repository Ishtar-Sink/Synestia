<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** A feature `apps/web/src/features/onboarding/` tem quatro telas fora do shell (`/setup`, `/setup/totp`, `/sign-in` e `/target-date`), num `OnboardingLayout` próprio, como o `viewBoasVindas` do protótipo, e a guarda de sessão `requireSession`, ligada ao `beforeLoad` da `appLayoutRoute` da TASK-05. A guarda lê `GET /api/v1/sessions` e decide pelo `code` do problem+json: `setup_required` leva ao cadastro, `unauthenticated` ao login e `totp_required` à configuração do TOTP (RF-01, RF-02, RN-02). O resultado preenche `RouterContext.session` com a conta e o `signOut`, o que dá nome ao menu da conta e liga o "Sair" da TASK-05. Formulários com `react-hook-form` e `zod` ([project/stack-09]), campos e avisos da Vega e textos no namespace `onboarding` ([project/language-06]).

**Fluxo do primeiro acesso.** Cadastro (passo 1 de 3) → TOTP com QR code, confirmação e códigos de recuperação (passo 2) → data-alvo com "Não tenho data" (passo 3) → Hoje. A importação do primeiro pacote, passo 5 do "Fluxo principal" da spec, fica na tela da TASK-09, aberta pelas Configurações e pelo estado vazio de Estudar; o passo de baixar para uso offline do protótipo é da SPEC-002.

**Decisões:**
- **Guarda pelo `code` do erro de `GET /sessions`**, e não por uma rota "quem sou eu" à parte, porque o contrato da spec não tem outra rota de leitura da conta. O código `setup_required` (instância sem contas) e os campos da conta e da data-alvo na resposta de sessões são o contrato assumido da TASK-06; o passo 3 manda parar e registrar o bloqueio se o `schema.d.ts` gerado não os tiver.
- **QR code desenhado no cliente com `uqr`** (MIT, sem dependências, só a matriz), num SVG com `fill` por token. Descartados: a imagem PNG em base64 do `totp-rs` (exigiria `img-src data:` na CSP, RNF-09) e o pacote `qrcode` (maior e com saída em `data:` URL ou HTML).
- **Mesma tela para definir e editar a data-alvo**, com `?onboarding=true` mudando o passo e os botões; remover envia `date: null`, como no `PUT /account/target-date` da spec. A data de hoje vem do fuso do navegador por `Intl` ([project/code-style-05], RN-12), e a data passada é recusada no formulário.
- **Erros de estudo e de credencial em `Callout` neutro**, nunca `danger` (RN-14); a mensagem de login é a mesma exista ou não a conta (CB-02, RF-04), e o `rate_limited` mostra a espera em segundos com plural ICU.
- **Fixtures do e2e em TypeScript com `satisfies`** sobre os tipos de `schema.d.ts`: se a API da TASK-06 mudar, o typecheck acusa a fixture desatualizada.

**Dependência nova** ([project/stack-11]): `uqr` 0.1 (MIT), geração da matriz do QR code do TOTP.

**Riscos.** O nome dos campos e do código `setup_required` depende da TASK-06; o risco é contido pelo `gen:api` e pelo typecheck das fixtures. Os códigos de recuperação aparecem uma única vez; recarregar a tela antes de continuar pede um segredo novo ao servidor.

**Referências da spec.** RF-01, RF-02, RF-03, RF-09, CT-01, CT-08, CB-01, CB-02, RN-01, RN-02, RN-12, RN-14; "Fluxo principal" passos 2 a 4 e FA-01; "Contratos e interfaces" (`/setup`, `/sessions`, `/account/totp`, `/account/target-date`); CA-01 e CA-07.

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts`, `apps/web/src/app/api/schema.d.ts` e `apps/web/package.json` também são alterados pela TASK-09 e pela TASK-17, na mesma onda 4: o Coordenador sequencia as edições, e o `gen:api` roda de novo depois da última tarefa de servidor da onda. As TASK-10 a TASK-13 alteram `apps/server/src/http/router.rs` e `apps/server/src/lib.rs`, sem arquivo em comum com esta.
