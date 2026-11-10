### Concluída quando

- [ ] O crate `synestia-server` compila sem warnings e os comandos `serve`, `openapi`, `backup` e `restore` existem, com `backup` e `restore` reservados para a TASK-14.

  > Como comprovar: rodar `cargo run -q -p synestia-server -- --help` e ver os quatro subcomandos; o `cargo clippy` da Verificação termina sem nenhuma linha.

- [ ] Toda resposta, em `/` e em `/api/v1`, tem CSP sem inline, `frame-ancestors 'none'`, `Referrer-Policy` e `nosniff`, e o HSTS só sai com TLS.

  > Como comprovar: abrir `server-http-tests.txt` e ver `root_has_security_headers`, `api_has_security_headers` e `hsts_is_sent_only_with_https_public_url` com `ok`.

- [ ] Toda alteração sem a origem do próprio app é recusada com `csrf_rejected`, e a leitura passa.

  > Como comprovar: em `server-http-tests.txt`, ver os quatro testes de `http_csrf` com `ok`.

- [ ] Os erros saem em `application/problem+json` com `code` estável, e nenhuma rota da API cai no frontend.

  > Como comprovar: em `server-http-tests.txt`, ver `unknown_api_route_returns_problem_json` e `api_route_never_falls_back_to_index` com `ok`.

- [ ] O relógio e a geração de ids são injetáveis, e o apoio de testes sobe um PostgreSQL real com as migrações.

  > Como comprovar: em `server-unit-tests.txt`, ver `fixed_clock_advances` e `sequential_ids_are_version_7_and_ordered` com `ok`; em `server-http-tests.txt`, ver `init_migration_creates_set_updated_at` com `ok`.

- [ ] A imagem Docker roda sem root, o `docker-compose.yml` sobe o app com o PostgreSQL e o `/healthz` responde.

  > Como comprovar: abrir `docker-healthz.txt` e ver `{"status":"ok","database":"ok"}` e o usuário `10001`.

- [ ] O `.env.example` documenta todas as variáveis `SYNESTIA_`, e a CI audita as dependências Rust e mede a cobertura das camadas de domínio.

  > Como comprovar: abrir `.env.example` e ver as dez variáveis com comentário; o `cargo deny check` da Verificação termina sem erro; abrir `.github/workflows/ci.yml` e ver o passo `cargo llvm-cov` com `--fail-under-lines 80`.
