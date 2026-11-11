<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** A feature `apps/web/src/features/onboarding/` tem quatro telas fora do shell (`/setup`, `/setup/totp`, `/sign-in` e `/target-date`), num `OnboardingLayout` próprio, como o `viewBoasVindas` do protótipo, e a guarda de sessão `requireSession`, ligada ao `beforeLoad` da `appLayoutRoute` da TASK-05. A guarda lê `GET /api/v1/account` e decide pelo `code` do problem+json: `totp_required` leva à configuração do TOTP e `unauthenticated` leva ao cadastro ou ao login, conforme `GET /api/v1/setup` diga que a instância ainda não tem conta (RF-01, RF-02, RN-02). O resultado preenche `RouterContext.session` com a conta e o `signOut`, o que dá nome ao menu da conta e liga o "Sair" da TASK-05. Formulários com `react-hook-form` e `zod` ([project/stack-09]), campos e avisos da Vega e textos no namespace `onboarding` ([project/language-06]).

**Fluxo do primeiro acesso.** Cadastro (passo 1 de 3) → TOTP com QR code, confirmação e códigos de recuperação (passo 2) → data-alvo com "Não tenho data" (passo 3) → Hoje. A importação do primeiro pacote, passo 5 do "Fluxo principal" da spec, fica na tela da TASK-09, aberta pelas Configurações e pelo estado vazio de Estudar; o passo de baixar para uso offline do protótipo é da SPEC-002.

**Decisões:**
- **Guarda pela API que a TASK-06 entregou** (ajuste 1): `GET /account` traz o nome, o fuso e a data-alvo e responde 401 `unauthenticated` ou 403 `totp_required`; a instância sem conta é vista por `GET /setup` (`{ needed }`), consultado só depois de um 401, para não somar uma requisição a cada navegação. `GET /sessions` serve só para achar a sessão atual no "Sair". Alternativa descartada: mudar o servidor para o contrato que o plano supunha (`setup_required`, campos da conta em `/sessions`, remoção por `PUT` com `null`, nome da prova opcional e segundos no corpo), porque a TASK-06 já está concluída e o contrato dela está no OpenAPI.
- **Correção do OpenAPI da TASK-06** (ajuste 2): o parâmetro `format` de `GET /account/export` apontava para `ExportFormat` sem registrá-lo, e o `openapi-typescript` recusa a `$ref` quebrada. A correção é `#[param(inline)]`, com o teste `openapi_refs` como regressão. Alternativa descartada: registrar `ExportFormat` em `components`, que espalha um tipo de parâmetro de consulta pelo schema sem ganho para o app.
- **`baseUrl` com a origem da página no `apiClient`** (ajuste 3): com rotas no OpenAPI, os caminhos gerados já trazem `/api/v1`, e o `baseUrl: '/api/v1'` da TASK-05, escrito quando o schema estava vazio, dobraria o prefixo. O plano previa `baseUrl: ''`, mas o cliente usa `globalThis.location.origin`: o comentário em `client.ts` registra que o `Request` exige URL absoluta fora do navegador, como nos testes. Alternativa descartada: tirar o prefixo dos caminhos no servidor, que mudaria o contrato publicado.
- **Mesma marca no onboarding** (ajuste 4): `SynestiaMark` passa a ser exportada de `app-shell.tsx`, sem outra mudança, para o `OnboardingLayout` usar a mesma marca do `AppLayout`.
- **Testes de navegador do shell com a API simulada** (ajuste 5): a guarda no `beforeLoad` da `appLayoutRoute` vale para todas as telas do shell, então `app-shell.spec.ts` e `app-shell.print.spec.ts` da TASK-05 passam a simular `GET /account`; os prints do shell mostram "Victor" no menu da conta. Alternativa descartada: ligar a guarda só nas rotas novas, que deixaria o estudo aberto sem TOTP (RF-02).
- **Guarda na criação da `appLayoutRoute` e Lighthouse em `/sign-in`** (ajuste 6): o `route.update` do TanStack Router não aceita `beforeLoad`, então a guarda entra em `root-routes.tsx`, com um `errorComponent` traduzido para falhas do servidor. Na CI o Lighthouse sobe só o front, e `/` passa a exigir sessão; `/sign-in` é a tela pública. Alternativa descartada: uma rota intermediária com a guarda, que não passaria a sessão ao menu da conta. Os testes contornam a falta de cabeçalhos e de 204 no `mockFetch` com um `fetch` próprio e status 200, sem mudar os helpers.
- **Nome da prova obrigatório e remoção por `DELETE`**, como no servidor (`TargetDate::parse` recusa nome vazio). **Fuso do cadastro** vem do navegador (`Intl.DateTimeFormat().resolvedOptions().timeZone`). **Tempo de espera** do `rate_limited` vem do cabeçalho `Retry-After`, lido no `onboarding-api.ts` numa `RateLimitedProblem`, sem mudar o `client.ts` da TASK-05.
- **QR code desenhado no cliente com `uqr`** (MIT, sem dependências, só a matriz), num SVG com `fill` por token. Descartados: a imagem PNG em base64 do `totp-rs` (exigiria `img-src data:` na CSP, RNF-09) e o pacote `qrcode` (maior e com saída em `data:` URL ou HTML).
- **Mesma tela para definir e editar a data-alvo**, com `?onboarding=true` mudando o passo e os botões; remover usa `DELETE /account/target-date`, como na API da TASK-06. A data de hoje vem do fuso do navegador por `Intl` ([project/code-style-05], RN-12), e a data passada é recusada no formulário.
- **Erros de estudo e de credencial em `Callout` neutro**, nunca `danger` (RN-14); a mensagem de login é a mesma exista ou não a conta (CB-02, RF-04), e o `rate_limited` mostra a espera em segundos com plural ICU.
- **Fixtures do e2e em TypeScript com `satisfies`** sobre os tipos de `schema.d.ts`: se a API da TASK-06 mudar, o typecheck acusa a fixture desatualizada.

**Dependência nova** ([project/stack-11]): `uqr` `^0.1.3` (MIT), geração da matriz do QR code do TOTP.

**Arquivos principais.**
- `apps/server/src/identity/interface/dto.rs`: `#[param(inline)]` no campo `format` de `ExportQuery`.
- `apps/server/tests/openapi_refs.rs` (novo): confere que toda `$ref` do OpenAPI aponta para um schema registrado.
- `apps/web/src/features/onboarding/onboarding-api.ts`: chamadas da API de identidade sobre o `apiClient`, `createAdminAccount` (envia o fuso do navegador) e `RateLimitedProblem` com o `Retry-After`.
- `apps/web/src/features/onboarding/session-guard.ts`: `loadSession` e `requireSession`, que escolhem o redirecionamento (TOTP, cadastro ou login).
- `apps/web/src/features/onboarding/onboarding-layout.tsx` e `onboarding-layout.module.css`: cartão centrado, marca e indicador "Passo N de 3".
- `apps/web/src/features/onboarding/setup-screen.tsx`, `totp-setup-screen.tsx`, `totp-qr-code.tsx`, `sign-in-screen.tsx` e `target-date-screen.tsx`: as cinco telas, cada uma com seu `.test.tsx` ou `.test.ts`.
- `apps/web/src/app/routes.tsx`: rotas `/setup`, `/setup/totp`, `/sign-in` e `/target-date`, com `beforeLoad` próprio na última.
- `apps/web/src/app/root-routes.tsx`: guarda de sessão e `errorComponent` na `appLayoutRoute`.
- `apps/web/src/app/api/client.ts` e `schema.d.ts`: `apiClient` com `baseUrl` corrigido e tipos regenerados por `gen:api`; `client.test.ts` confere o caminho da requisição.
- `apps/web/src/app/app-shell.tsx`: exporta `SynestiaMark`.
- `apps/web/src/i18n/pt-br/onboarding.json` e `index.ts`: textos do namespace `onboarding` e as mensagens por `code`.
- `apps/web/e2e/onboarding.spec.ts`, `onboarding.print.spec.ts` e `fixtures/onboarding/identity-fixtures.ts`: e2e, prints e fixtures tipadas.
- `apps/web/e2e/app-shell.spec.ts` e `app-shell.print.spec.ts`: simulam `GET /account` com o `mockApi`.
- `apps/web/lighthouserc.json`: audita `/sign-in`.
- `apps/web/package.json`: dependência `uqr`.

**Verificação.** A Verificação da tarefa passou sem falhas. A regressão ficou igual ao baseline em dois comandos e teve um acréscimo, o do teste `openapi_refs`. Foram gravadas 13 evidências em `TASK-07/evidencias/`: a saída dos testes unitários, a do e2e e 11 prints (360 e 1280 px, claro e escuro, com os estados carregando e erro). EV-01, EV-02 e EV-07 mudaram depois da primeira geração e foram conferidas de novo.

**Pontos de atenção.**
- Os testes de navegador usam a API simulada (`mockApi`). O fluxo contra o servidor real não é coberto por esta tarefa.
- A guarda foi ligada na criação da `appLayoutRoute`, e não por `route.update` como o registro de execução previa no ajuste 5; o ajuste 6 substituiu essa escolha.
- Os campos da API dependem da TASK-06. Uma mudança no contrato exige rodar `gen:api` de novo; o typecheck das fixtures acusa o descompasso.
- `routes.tsx`, `i18n/pt-br/index.ts`, `schema.d.ts` e `package.json` também são alterados pela TASK-09 e pela TASK-17 na mesma onda (ver "Arquivos em comum com a onda").
- Limitações conhecidas: a importação do primeiro pacote (TASK-09) e o passo offline (SPEC-002) não entram aqui.

**Riscos.** O nome dos campos depende da API da TASK-06; o risco é contido pelo `gen:api` e pelo typecheck das fixtures. Os códigos de recuperação aparecem uma única vez; recarregar a tela antes de continuar pede um segredo novo ao servidor.

**Referências da spec.** RF-01, RF-02, RF-03, RF-09, CT-01, CT-08, CB-01, CB-02, RN-01, RN-02, RN-12, RN-14; "Fluxo principal" passos 2 a 4 e FA-01; "Contratos e interfaces" (`/setup`, `/sessions`, `/account/totp`, `/account/target-date`); CA-01 e CA-07.

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts`, `apps/web/src/app/api/schema.d.ts` e `apps/web/package.json` também são alterados pela TASK-09 e pela TASK-17, na mesma onda 4: o Coordenador sequencia as edições, e o `gen:api` roda de novo depois da última tarefa de servidor da onda. As TASK-10 a TASK-13 alteram `apps/server/src/http/router.rs` e `apps/server/src/lib.rs`, sem arquivo em comum com esta.
