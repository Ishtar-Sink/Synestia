## Registro de execução

| # | Data | Etapa | Resultado | Detalhe |
|---|---|---|---|---|
| 1 | 2026-11-11 | início | in_progress | aprovada em 2026-11-10T23:41:03Z; modelo: claude-opus-5-5 |
| 2 | 2026-11-11 | baseline | coletado | 3 comando(s); códigos de saída: 0, 0, 0 |
| 3 | 2026-11-11 | ajuste | in_progress | Passos 3 e 4: guarda e chamadas pela API da TASK-06 (GET /account, GET /setup, sessão atual por GET /sessions); Passo 6: cadastro com o fuso do navegador; Passo 8: tempo de espera do Retry-After; Passo 9: nome da prova obrigatório e remoção por DELETE; Passo 11: fixtures com setupNeeded, profileOk e GET /account dinâmico; Mudar e Detalhes técnicos alinhados |
| 4 | 2026-11-11 | ajuste | in_progress | Mudar e Passo 1: correção do OpenAPI da TASK-06 (#[param(inline)] em ExportQuery.format) com o teste de regressão openapi_refs; Verificação: roda o openapi_refs; Detalhes técnicos: decisão da correção |
| 5 | 2026-11-11 | ajuste | in_progress | Mudar e Passo 1: baseUrl vazio no apiClient da TASK-05, com o teste client.test.ts, e formatação do schema.d.ts gerado; Detalhes técnicos: decisão do baseUrl |
| 6 | 2026-11-11 | ajuste | in_progress | Mudar e Passo 5: app-shell.tsx exporta a SynestiaMark para o OnboardingLayout |
| 7 | 2026-11-11 | ajuste | in_progress | Mudar e Passo 10: specs do shell da TASK-05 simulam GET /account com o mockApi e a guarda entra por appLayoutRoute.update; Verificação: roda o e2e/app-shell.spec.ts; Detalhes técnicos: decisão |
| 8 | 2026-11-11 | ajuste | in_progress | Mudar e Passo 10: guarda e errorComponent em root-routes.tsx; Lighthouse audita /sign-in; Detalhes técnicos: decisões e contornos dos helpers de teste |
| 9 | 2026-11-11 | evidências antecipadas | geradas | 13 evidências; a conferir: EV-01 onboarding-unit.txt, EV-02 onboarding-e2e.txt, EV-03 cadastro-360-claro.png, EV-04 cadastro-1280-escuro.png, EV-05 cadastro-erro-360-escuro.png, EV-06 totp-1280-claro.png, EV-07 totp-carregando-360-claro.png, EV-08 totp-falha-360-escuro.png, EV-09 recuperacao-1280-escuro.png, EV-10 login-360-escuro.png, EV-11 login-recusado-1280-claro.png, EV-12 data-alvo-360-claro.png, EV-13 data-alvo-edicao-1280-escuro.png |
| 10 | 2026-11-11 | execução | executed | evidências antecipadas geradas sem erro |
| 11 | 2026-11-11 | conferência | usuário | EV-01 onboarding-unit.txt conferida pelo usuário (sha256 527454e5) |
| 12 | 2026-11-11 | conferência | usuário | EV-02 onboarding-e2e.txt conferida pelo usuário (sha256 ff71de96) |
| 13 | 2026-11-11 | conferência | usuário | EV-03 cadastro-360-claro.png conferida pelo usuário (sha256 328c0410) |
| 14 | 2026-11-11 | conferência | usuário | EV-04 cadastro-1280-escuro.png conferida pelo usuário (sha256 46cb6fc5) |
| 15 | 2026-11-11 | conferência | usuário | EV-05 cadastro-erro-360-escuro.png conferida pelo usuário (sha256 440cacda) |
| 16 | 2026-11-11 | conferência | usuário | EV-06 totp-1280-claro.png conferida pelo usuário (sha256 02147093) |
| 17 | 2026-11-11 | conferência | usuário | EV-07 totp-carregando-360-claro.png conferida pelo usuário (sha256 46e10acf) |
| 18 | 2026-11-11 | conferência | usuário | EV-08 totp-falha-360-escuro.png conferida pelo usuário (sha256 32956e85) |
| 19 | 2026-11-11 | conferência | usuário | EV-09 recuperacao-1280-escuro.png conferida pelo usuário (sha256 4566bcc1) |
| 20 | 2026-11-11 | conferência | usuário | EV-10 login-360-escuro.png conferida pelo usuário (sha256 3b9c957b) |
| 21 | 2026-11-11 | conferência | usuário | EV-11 login-recusado-1280-claro.png conferida pelo usuário (sha256 ecb6f5f3) |
| 22 | 2026-11-11 | conferência | usuário | EV-12 data-alvo-360-claro.png conferida pelo usuário (sha256 9c072326) |
| 23 | 2026-11-11 | conferência | usuário | EV-13 data-alvo-edicao-1280-escuro.png conferida pelo usuário (sha256 39a47ef9) |
| 24 | 2026-11-11 | testes | passed | Verificação sem falhas; saída em validation/tests.out |
| 25 | 2026-11-11 | regressão | passed | 2 comando(s) iguais ao baseline; 1 com acréscimo |
| 26 | 2026-11-11 | evidências | pending | evidência sem conferência humana; conferida(s) mantida(s): EV-03 cadastro-360-claro.png, EV-04 cadastro-1280-escuro.png, EV-05 cadastro-erro-360-escuro.png, EV-06 totp-1280-claro.png, EV-08 totp-falha-360-escuro.png, EV-09 recuperacao-1280-escuro.png, EV-10 login-360-escuro.png, EV-11 login-recusado-1280-claro.png, EV-12 data-alvo-360-claro.png, EV-13 data-alvo-edicao-1280-escuro.png; mudou: EV-01 onboarding-unit.txt, EV-02 onboarding-e2e.txt, EV-07 totp-carregando-360-claro.png |
| 27 | 2026-11-11 | conferência | usuário | EV-01 onboarding-unit.txt conferida pelo usuário (sha256 5d30ed1b) |
| 28 | 2026-11-11 | conferência | usuário | EV-02 onboarding-e2e.txt conferida pelo usuário (sha256 845fcb2a) |
| 29 | 2026-11-11 | conferência | usuário | EV-07 totp-carregando-360-claro.png conferida pelo usuário (sha256 9d231786) |
| 30 | 2026-11-11 | evidências | passed | 13 evidência(s) em TASK-07/evidencias/ |
| 31 | 2026-11-11 | conclusão | done | testes, regressão e evidências passed; critérios de conclusão marcados |

## Histórico de ajustes

| # | Data | Origem | Resumo |
|---|---|---|---|
| 1 | 2026-11-11 | agente | Passos 3 e 4: guarda e chamadas pela API da TASK-06 (GET /account, GET /setup, sessão atual por GET /sessions); Passo 6: cadastro com o fuso do navegador; Passo 8: tempo de espera do Retry-After; Passo 9: nome da prova obrigatório e remoção por DELETE; Passo 11: fixtures com setupNeeded, profileOk e GET /account dinâmico; Mudar e Detalhes técnicos alinhados |
| 2 | 2026-11-11 | agente | Mudar e Passo 1: correção do OpenAPI da TASK-06 (#[param(inline)] em ExportQuery.format) com o teste de regressão openapi_refs; Verificação: roda o openapi_refs; Detalhes técnicos: decisão da correção |
| 3 | 2026-11-11 | agente | Mudar e Passo 1: baseUrl vazio no apiClient da TASK-05, com o teste client.test.ts, e formatação do schema.d.ts gerado; Detalhes técnicos: decisão do baseUrl |
| 4 | 2026-11-11 | agente | Mudar e Passo 5: app-shell.tsx exporta a SynestiaMark para o OnboardingLayout |
| 5 | 2026-11-11 | agente | Mudar e Passo 10: specs do shell da TASK-05 simulam GET /account com o mockApi e a guarda entra por appLayoutRoute.update; Verificação: roda o e2e/app-shell.spec.ts; Detalhes técnicos: decisão |
| 6 | 2026-11-11 | agente | Mudar e Passo 10: guarda e errorComponent em root-routes.tsx; Lighthouse audita /sign-in; Detalhes técnicos: decisões e contornos dos helpers de teste |
