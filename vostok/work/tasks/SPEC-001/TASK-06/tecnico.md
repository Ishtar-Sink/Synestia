<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Contexto `identity` em DDD, com as rotas declaradas relativas a `/api/v1` e registradas no `api_routes()` da TASK-04, ([project/architecture-10]): regras puras no `domain` (bloqueio, inatividade, validações), orquestração no `application`, `sqlx`, Argon2id, TOTP e criptografia no `infrastructure`, e HTTP só no `interface`. Os horários vêm do `Clock` e os ids do `IdGenerator` do `AppState` da TASK-04, para os testes de bloqueio, TOTP e inatividade rodarem com o `FixedClock` ([project/testing-05], RNF-16).

**Contrato para os outros contextos.** `identity::interface::current_account::CurrentAccount { account_id, session_id, time_zone, target_date }` é o extrator de toda rota de estudo: 401 `unauthenticated` sem sessão válida e 403 `totp_required` sem 2FA confirmado. Traz o fuso e a data-alvo para a missão do dia (TASK-10) e o limite da revisão (TASK-11) não consultarem as tabelas de `identity` (RN-12, RN-08). `PendingAccount` aceita a sessão ainda sem TOTP, só para configurar o 2FA e sair. Os testes dos outros contextos usam `tests/support/identity.rs` (`signed_in_client`).

**Decisões:**
- **Uma conta ativa garantida no banco**, por índice único parcial `((true)) where deleted_at is null`, além da checagem na aplicação ([project/database-03], RN-01, CB-01). Descartado: só a checagem na aplicação, que deixa a corrida de dois cadastros simultâneos.
- **Sessão opaca no banco**, com o token em cookie e só o SHA-256 guardado. Descartado JWT: não permite listar nem encerrar sessões (RF-05).
- **2FA em dois passos no mesmo `POST /account/totp`** (`start` devolve o segredo, a URI e o QR code; `confirm` ativa e devolve 8 códigos de recuperação, do risco "2FA atrasa o primeiro uso"). O passo de 30 s usado fica gravado para recusar a reutilização do código.
- **Bloqueio progressivo por escopo** (`setup`, `login`, `totp`) em `auth_throttles`, com espera de 1 s na 3ª falha dobrando até 15 min, e chave pelo hash do e-mail, sem depender do IP do cliente atrás do Caddy. A resposta de falha é sempre `invalid_credentials`, com o hash fictício do Argon2 para o tempo ser igual (CB-02, [project/security-06]). A recuperação de senha por e-mail não existe na fase 1; os códigos de recuperação fazem esse papel.
- **Segredo TOTP cifrado** com XChaCha20-Poly1305 e a chave derivada por SHA-256 do arquivo de `SYNESTIA_ENCRYPTION_KEY_FILE` ([project/security-11]), o que aceita qualquer formato do arquivo gerado pela TASK-04.
- **Exportação genérica** pelas tabelas com coluna `account_id` do `information_schema`, para que respostas, caderno, revisões e rascunhos (TASK-10 a TASK-13) entrem sem mudar o `identity`. O CSV é um ZIP com um arquivo por tabela. O nome da tabela vem do catálogo e é citado com `quote_ident`, nunca da requisição ([project/security-09]). Descartado: um registro de exportadores por contexto, que obrigaria cada tarefa a mexer no `identity`.
- **Exclusão por anonimização da própria linha de `accounts`** (nome trocado, e-mail, hash, segredos e data-alvo apagados, `deleted_at` gravado), com as linhas de estudo mantidas no mesmo id (RN-16, [project/privacy-07]). Depois dela, o primeiro acesso volta a valer.
- **Fuso IANA na conta** (`time_zone`, padrão `America/Sao_Paulo`), validado pelo `time-tz`, que funciona com o crate `time` já fixado. Descartado `chrono-tz`, que traria o `chrono` ao lado do `time`.
- **Rotas além do contrato da spec**, todas compatíveis: `GET /api/v1/setup` (o app decide se mostra o primeiro acesso), `GET /api/v1/account` (perfil para o menu da conta e Hoje), `DELETE /api/v1/account/target-date` (remover a data, CT-08) e `PUT /api/v1/account/session-timeout` (tempo de inatividade de RF-06 e RF-64, com 5, 15, 30 ou 60 minutos).

**Dependências novas ([project/stack-11]).** `argon2` (RNF-08, [project/security-02]); `totp-rs` (TOTP e QR code, RF-02); `chacha20poly1305` e `sha2` (segredo em repouso e hash dos tokens); `rand` (tokens e códigos); `base64` (token no cookie e QR code); `time-tz` (fuso do usuário, RN-12); `zip` e `csv` (exportação em CSV, RF-07); `axum-extra` com `cookie` (leitura e escrita do cookie da sessão).

**Riscos.**
- O `spawn_app()` da TASK-04 não cria o arquivo de `SYNESTIA_ENCRYPTION_KEY_FILE`; esta tarefa altera o `tests/support/mod.rs` para gravar uma chave de teste no `data_dir`, o que vale para os testes de todos os contextos.
- **`Secure` ligado ao TLS** (`config.uses_tls()`), como o HSTS da TASK-04: em produção o `public_url` é `https://synestia.local` e o cookie sai `Secure`; nos testes em `http://127.0.0.1` o `reqwest` não reenviaria um cookie `Secure`. O atributo é conferido no teste unitário do `session_cookie`.
- **Queries checadas na compilação** (`sqlx::query!`) com a pasta `.sqlx/` versionada, como a TASK-04 pede para o `SQLX_OFFLINE`. A pasta é criada aqui e recebe arquivos também das TASK-08, TASK-10 e seguintes; o `cargo sqlx prepare --workspace` regera tudo, então quem roda por último na onda regera a pasta inteira.
- A anonimização mantém o texto dos rascunhos de redação ligados à conta excluída; se a TASK-13 julgar o rascunho dado pessoal, ela o apaga na exclusão.

**Referências da spec.** RF-01 a RF-09, RN-01, RN-02, RN-12, RN-16, CB-01, CB-02, CT-01 a CT-07, RNF-08, RNF-16; FA-09; códigos `totp_required`, `totp_invalid`, `rate_limited` e `setup_already_done`; `SYNESTIA_SESSION_IDLE_MINUTES` e `SYNESTIA_ENCRYPTION_KEY_FILE`.

**Arquivos em comum com a onda.** `apps/server/Cargo.toml`, `apps/server/src/lib.rs` e `apps/server/src/http/router.rs`, alterados também pela TASK-08 e pela TASK-14 (o `zip` entra pela TASK-06 e pela TASK-08). `apps/server/tests/support/mod.rs` só por esta tarefa. O Coordenador executa esses trechos em sequência.

**O que mudou na execução.** Os 23 passos do planejamento foram executados. O histórico de ajustes da tarefa está vazio, então o planejamento não foi reescrito. Nenhuma decisão nova foi registrada na execução; valem as decisões acima.

- **Alterados:** `apps/server/Cargo.toml` (+10 linhas, as dez dependências), `apps/server/src/lib.rs` (+1), `apps/server/src/http/router.rs` (+1 e -1, o `merge` em `api_routes()`) e `apps/server/tests/support/mod.rs` (+16, a chave de teste e o `pub mod identity`).
- **Criados e ainda não rastreados:** as duas migrações, todo o `apps/server/src/identity/` (domínio, aplicação, infraestrutura e interface), os três arquivos de teste de integração, `apps/server/tests/support/identity.rs` e a pasta `.sqlx/`.
- **Verificação:** 18 testes de regras passam (`cargo test -p synestia-server --lib identity::`). 20 testes de integração passam: 7 em `identity_setup`, 7 em `identity_sessions` e 6 em `identity_account_data`. Os 19 testes fora da identidade continuam passando na regressão.
- **OpenAPI:** a regressão ganhou oito caminhos: `/api/v1/setup`, `/api/v1/sessions`, `/api/v1/sessions/{id}`, `/api/v1/account`, `/api/v1/account/totp`, `/api/v1/account/target-date`, `/api/v1/account/session-timeout` e `/api/v1/account/export`.
- **Clippy:** `cargo clippy -p synestia-server --all-targets -- -D warnings` tem 0 avisos. O código de saída 1 que aparece nessa linha vem do `grep -c`, que sai com 1 quando não acha nenhuma linha.

**Pontos de atenção.**

- Nada foi commitado. Os arquivos novos e a pasta `.sqlx/` aparecem como não rastreados até a finalização.
- `Cargo.toml`, `lib.rs` e `router.rs` também são alterados pela TASK-08 e pela TASK-14. O `.sqlx/` é regenerado com `cargo sqlx prepare --workspace`, e quem roda por último na onda regenera a pasta inteira.
- Em HTTP, o cookie sai sem `Secure`. O comportamento é coberto pelo teste `session_cookie_drops_secure_only_without_tls`.
- Não há saída guardada em `evidencias/` para o `cargo fmt --all -- --check` da Verificação, nem para o `SQLX_OFFLINE=true cargo check` do passo 18.
- Quatro rotas foram planejadas na tarefa e não aparecem na lista de rotas da spec: `GET /api/v1/setup` (diz se o primeiro acesso é necessário), `GET /api/v1/account` (perfil), `DELETE /api/v1/account/target-date` (remove a data-alvo, RF-09) e `PUT /api/v1/account/session-timeout` (tempo de inatividade). Elas estão no OpenAPI, que é a fonte dos tipos do app.
