### Baseline

- `git ls-files -- docs/estudos docs/kt README.md LICENSE | sort`
- `python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print(sorted(w['jobs']))"`
- `python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print([s.get('run', s.get('uses')) for s in w['jobs']['rust']['steps']][:5])"`

### Verificação

```bash
cargo fmt --all -- --check
cargo clippy -q -p synestia-server --all-targets -- -D warnings
# evidência: server-unit-tests.txt
cargo test -p synestia-server --lib 2>&1 | grep -E '^test |^test result'
# evidência: server-http-tests.txt
cargo test -p synestia-server --test http_security_headers --test http_csrf --test http_health --test http_problem --test http_static_files 2>&1 | grep -E '^test |^test result'
# evidência: openapi.txt
cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; d=json.load(sys.stdin); print(d['openapi'], d['info']['title'], sorted(d['paths']))"
cargo deny check advisories licenses
docker compose config -q
docker compose build && docker compose pull --ignore-buildable
# evidência: docker-healthz.txt
mkdir -p secrets && { [ -f secrets/synestia_key ] || openssl rand -hex 32 > secrets/synestia_key; } && docker compose up -d --no-build --wait && curl -sS --retry 15 --retry-connrefused --retry-delay 2 http://127.0.0.1:8080/healthz && echo && docker compose exec -T app id -u && docker compose down
```

### Evidências

- `server-unit-tests.txt` (automática, da verificação)
  - Título: Testes unitários da base do servidor passam
  - Prova: a configuração tem padrões seguros, o `Problem` serializa o `code` e o relógio e os ids são injetáveis ([project/self-hosting-05], [project/api-03], RNF-16).
  - Trecho: as linhas `test config::tests::defaults_are_safe ... ok`, `test http::state::tests::sequential_ids_are_version_7_and_ordered ... ok` e `test result: ok. 6 passed`.
  - Falha: `FAILED` ou `test result: FAILED`.
  - Requer: `apps/server/src/config.rs`, `apps/server/src/http/state.rs`, `apps/server/src/http/problem.rs`
- `server-http-tests.txt` (automática, da verificação)
  - Título: Cabeçalhos, CSRF, erros e frontend testados
  - Prova: os cabeçalhos de segurança saem em `/` e em `/api/v1`, a alteração sem origem é recusada, o erro sai em `problem+json` e o frontend volta ao `index.html` fora da API (RNF-08, RNF-09, [project/api-03], [project/architecture-02]).
  - Trecho: as 13 linhas `test ... ok`, entre elas `root_has_security_headers`, `unsafe_request_without_origin_is_rejected` e `api_route_never_falls_back_to_index`, e cinco `test result: ok.`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
  - Requer: `apps/server/tests/support/mod.rs`, `apps/server/src/http/router.rs`
- `openapi.txt` (automática, da verificação)
  - Título: OpenAPI gerado pelo binário
  - Prova: o comando `openapi` imprime o contrato gerado do código Rust, com o `/healthz` ([project/api-02]).
  - Trecho: a linha `3.1.0 Synestia API ['/healthz']`.
  - Falha: `error: unrecognized subcommand` ou `json.decoder.JSONDecodeError`.
  - Requer: `apps/server/src/main.rs`
- `docker-healthz.txt` (automática, da verificação)
  - Título: Imagem Docker sobe e responde no /healthz
  - Prova: o `docker-compose.yml` sobe o app com o PostgreSQL, aplica as migrações, o `/healthz` responde e o processo roda sem root (RNF-11, [project/self-hosting-02], [project/self-hosting-07]).
  - Trecho: a linha `{"status":"ok","database":"ok"}` e a linha `10001`.
  - Falha: `curl: (7) Failed to connect`, `"database_unavailable"`, `0` no lugar de `10001` ou erro do `docker compose`.
  - Requer: `Dockerfile`, `docker-compose.yml`, `apps/server/src/main.rs`
