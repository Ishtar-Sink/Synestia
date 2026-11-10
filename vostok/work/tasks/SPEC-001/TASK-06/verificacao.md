### Baseline

- `cargo test -p synestia-server 2>&1 | grep '^test ' | grep -v 'identity' | sort`
- `cargo clippy -p synestia-server --all-targets -- -D warnings 2>&1 | grep -cE '^(warning|error)'`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print('\n'.join(sorted(json.load(sys.stdin)['paths'])))"` (muda): a tarefa acrescenta as rotas `/api/v1/setup`, `/api/v1/sessions`, `/api/v1/sessions/{id}` e `/api/v1/account/...`

### Verificação

```bash
cargo fmt --all -- --check
cargo clippy -p synestia-server --all-targets -- -D warnings
# evidência: identity-unit.txt
cargo test -p synestia-server --lib identity::
# evidência: identity-integration.txt
cargo test -p synestia-server --test identity_setup --test identity_sessions --test identity_account_data
# evidência: identity-openapi.txt
cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print('\n'.join(sorted(p for p in json.load(sys.stdin)['paths'] if p.startswith(('/api/v1/setup', '/api/v1/sessions', '/api/v1/account')))))"
```

### Evidências

- `identity-unit.txt` (automática, da verificação)
  - Título: Regras de bloqueio, inatividade e cookie
  - Prova: as regras do domínio passam: bloqueio que cresce a cada falha (RF-04), expiração por inatividade (RF-06), validação de e-mail, senha e fuso, e o cookie `HttpOnly`, `Secure` e `SameSite=Strict` (RNF-08).
  - Trecho: as linhas `test identity::domain::lockout::tests::wait_doubles_after_each_failure ... ok`, `test identity::domain::session::tests::session_expires_after_idle_minutes ... ok`, `test identity::interface::session_cookie::tests::session_cookie_is_httponly_secure_samesite_strict ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
- `identity-integration.txt` (automática, da verificação)
  - Título: Conta, 2FA, sessões e dados contra o PostgreSQL
  - Prova: contra um PostgreSQL real, o primeiro acesso cria a conta e recusa a segunda (RF-01, CT-02, CB-01), o estudo só abre com o TOTP confirmado (RF-02, CT-01), o login pede senha e TOTP (RF-03), o bloqueio cresce e não revela a conta (RF-04, CT-03, CB-02), a sessão encerrada e a ociosa perdem o acesso (RF-05, RF-06, CT-04, CT-05), a data-alvo é gravada (RF-09), e a exportação e a exclusão funcionam (RF-07, RF-08, CT-06, CT-07).
  - Trecho: `test setup_rejects_second_account_with_setup_already_done ... ok`, `test login_lockout_grows_with_each_failure ... ok`, `test idle_session_expires_after_five_minutes ... ok`, `test delete_account_anonymizes_and_keeps_study_rows ... ok` e três linhas `test result: ok`.
  - Falha: `FAILED`, `panicked` ou um `test result: FAILED`.
- `identity-openapi.txt` (automática, da verificação)
  - Título: Rotas de identidade publicadas no OpenAPI
  - Prova: o binário publica no OpenAPI as rotas do contrato da spec, base dos tipos gerados para o app ([project/api-02]).
  - Trecho: as linhas `/api/v1/account/export`, `/api/v1/account/target-date`, `/api/v1/account/totp`, `/api/v1/sessions/{id}` e `/api/v1/setup`.
  - Falha: saída vazia ou sem uma dessas rotas.
