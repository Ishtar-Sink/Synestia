<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Crate `synestia-server` (lib + bin) com `axum` 0.8 e `sqlx`, sem nenhum contexto de domínio ainda: só a infraestrutura HTTP comum (`apps/server/src/http/`), a configuração por `SYNESTIA_`, os logs em JSON, a primeira migração, o apoio dos testes de integração e o empacotamento (Docker, compose, `.env.example`). Os contextos das TASK-06 e TASK-08 a TASK-14 se registram nos pontos definidos aqui.

**Pontos de extensão para as outras tarefas** (contrato desta tarefa):
- `apps/server/src/http/router.rs`: `api_routes()` devolve `OpenApiRouter::new()`, e cada contexto acrescenta `.merge(crate::<contexto>::interface::routes::routes())`, com caminhos relativos a `/api/v1`. O `/healthz` fica fora do prefixo.
- `apps/server/src/lib.rs`: cada contexto acrescenta `pub mod <contexto>;`. `MIGRATOR`, `connect`, `build_state` e `serve` são públicos para o binário e os testes.
- `apps/server/src/http/state.rs`: `AppState { db, clock, ids, config }`, `Clock`, `IdGenerator`, `SystemClock`, `FixedClock` (com `set` e `advance`), `UuidV7Generator` e `SequentialIds`.
- `apps/server/src/http/problem.rs`: `Problem::new(status, code, title)` e `with_detail`; cada contexto converte o próprio erro de domínio em `Problem` na camada `interface` ([project/code-style-03]).
- `apps/server/tests/support/mod.rs`: `spawn_app()` e `spawn_app_with(|config| ...)` devolvem `TestApp { address, client, db, database_url, clock, ids, config, data_dir, web_dir }`; o `client` guarda cookies e manda `Origin` igual ao `address`, para passar no CSRF.
- `apps/server/src/main.rs`: `backup --out` e `restore --from` já existem e devolvem código 2 até a TASK-14.

**Decisões:**
- **CSRF pela origem** (`Origin` igual ao `SYNESTIA_PUBLIC_URL`, ou `Sec-Fetch-Site: same-origin` sem `Origin`), somado ao cookie `SameSite` da TASK-06, em vez de token sincronizado ou duplo envio: o app e a API têm a mesma origem, a checagem não pede estado no servidor nem código no cliente, e é a defesa recomendada pela OWASP para esse caso (RNF-08).
- **CSP estrita** (`default-src 'self'`, sem `unsafe-inline`, `frame-ancestors 'none'`), `Referrer-Policy: no-referrer` e HSTS só quando o `SYNESTIA_PUBLIC_URL` é `https`, porque o TLS termina no Caddy ([project/self-hosting-06], RNF-09).
- **Frontend servido de uma pasta** (`ServeDir` em `SYNESTIA_WEB_DIR`, variável nova documentada no `.env.example`), com volta ao `index.html` fora de `/api/`, em vez de embutir os arquivos no binário com `rust-embed`: o build Rust não passa a depender do build web, e a imagem continua com um processo só ([project/architecture-02]).
- **Primeira migração com `set_updated_at()`**, a função dos gatilhos de `updated_at` de todas as tabelas ([project/database-01]), em vez de uma migração vazia.
- **`SQLX_OFFLINE=true`** no Docker e na CI: as tarefas que usarem `sqlx::query!` geram e versionam a pasta `.sqlx/` com `cargo sqlx prepare --workspace`, porque nem a CI nem o build da imagem têm banco na compilação.
- **Rede do compose com sub-rede fixa** (`172.30.0.0/24`): o app vê o Caddy pelo gateway `172.30.0.1`, que o guia da TASK-26 põe em `SYNESTIA_TRUSTED_PROXIES` ([project/self-hosting-06]). A extração do IP do cliente pelo `X-Forwarded-For` fica com quem a usa (bloqueio progressivo, TASK-06); aqui o `Config` só lê e valida a lista.
- **Porta só no loopback** (`127.0.0.1:8080:8080`): o acesso é sempre pelo Caddy.
- **Runtime `debian:trixie-slim`**, com usuário `10001`, em vez de `distroless`: tem `ca-certificates` e deixa a TASK-14 instalar o que precisar sem trocar a base.
- **`deny.toml`** criado aqui, porque a TASK-01 deixou o `cargo deny check` condicionado a `apps/server/Cargo.toml`, e sem a lista de licenças ele recusa tudo.
- **Cobertura com `cargo llvm-cov`** só sobre `domain` e `application` (os outros caminhos ficam no `--ignore-filename-regex`) e condicionada à existência de uma pasta `domain`, para não falhar com zero linhas (RNF-13), como a TASK-01 previu.
- **Dependências** além das fixadas nas convenções ([project/stack-11]): `ipnet` (validar `SYNESTIA_TRUSTED_PROXIES` em CIDR), `tower` com `util` (o `oneshot` do fallback do frontend) e `tempfile` (pastas temporárias nos testes).

**Riscos.** A CSP sem `unsafe-inline` bloqueia atributos `style` em HTML injetado; o KaTeX em modo HTML usa esses atributos, e a TASK-18 precisa usar a saída MathML ou registrar uma exceção. Testes de integração sobem um container por teste: ficam lentos com dezenas de testes, e o Docker precisa estar no ar. A CI ainda não tem banco para `sqlx::query!`, daí o `SQLX_OFFLINE`.

**Referências da spec.** "Contratos e interfaces" (variáveis, comandos e API), "Componentes afetados" (`apps/server/Cargo.toml`, `main.rs`, `http/`, `migrations/`, `Dockerfile`, `docker-compose.yml`, `.env.example`), RNF-08, RNF-09, RNF-11, RNF-13, RNF-14, RNF-15, RNF-16, decisão 14 do registro.

**Arquivos em comum com a onda.** `.github/workflows/ci.yml`, que a TASK-05 também altera (Lighthouse e tamanho do pacote): as duas mexem em jobs diferentes (`rust` aqui, `web` lá), mas o Coordenador executa em sequência. `.gitignore` nasce aqui com as entradas de Rust e de Node; se a TASK-05 precisar de outra entrada, ela altera. A TASK-02 não toca em nada daqui.

**O que mudou na execução.**
- **Volta ao `index.html` com `ServeDir::fallback(ServeFile)`**, e não com `not_found_service`, que respondia 404 nas rotas do app; `spa_route_falls_back_to_index` cobre o caso, e `api_route_never_falls_back_to_index` garante que `/api/*` nunca cai no frontend.
- **`testcontainers-modules` 0.15** em vez de 0.13: a 0.13 trazia quatro vulnerabilidades do `astral-tokio-tar`, que só entra nos testes.
- **Exceções no `deny.toml`**, com o motivo no próprio arquivo: `RUSTSEC-2024-0436` (`paste`, macro de compilação sem manutenção, puxada pelo `utoipa-axum`) e `RUSTSEC-2026-0440` (`astral-tokio-tar`, só de teste). Nenhuma das duas tem falha conhecida; revisar quando o `utoipa-axum` e o `testcontainers` trocarem a dependência.
- **`backup` e `restore` num único braço do `match`** (o clippy acusa `match_same_arms`), devolvendo código 2 com "ainda não implementado" e `TODO(TASK-14)`.
- **Evidências com build separado:** a Verificação compila uma vez e as evidências rodam com `--no-build`, sem tempo-limite acima do padrão.

**Pontos de atenção.**
- A TASK-14 troca o braço de `backup`/`restore` pela implementação e remove o `TODO(TASK-14)`.
- `SYNESTIA_SESSION_IDLE_MINUTES` está com 5 no `.env.example`; a TASK-06, que usa a variável, confirma o padrão.
- Os testes de integração sobem um container por teste e exigem o Docker no ar.
