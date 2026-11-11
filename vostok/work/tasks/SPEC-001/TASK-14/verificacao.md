### Baseline

- `cargo test -p synestia-server --lib http:: 2>&1 | grep '^test ' | sort`
- `cargo test -p synestia-server --test http_problem --test http_health --test http_csrf --test http_static_files 2>&1 | grep '^test ' | sort`
- `cargo clippy -q -p synestia-server --all-targets -- -D warnings`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print('\n'.join(sorted(json.load(sys.stdin)['paths'])))"`
- `cargo run -q -p synestia-server -- backup --out /dev/null; echo "exit=$?"` (muda): o comando deixa de responder "ainda não implementado" com código 2 e passa a fazer o backup.

### Verificação

```bash
cargo fmt --all -- --check
cargo clippy -q -p synestia-server --all-targets -- -D warnings
# evidência: administration-unit-tests.txt
cargo test -p synestia-server --lib administration:: 2>&1 | grep -E '^test |^test result'
# evidência: administration-integration-tests.txt
cargo test -p synestia-server --test administration_backup_restore --test administration_backup_status 2>&1 | grep -E '^test |^test result'
docker compose build && docker compose pull --ignore-buildable
# evidência: backup-restore-docker.txt
mkdir -p secrets && { [ -f secrets/synestia_key ] || openssl rand -hex 32 > secrets/synestia_key; } && docker compose up -d --no-build --wait && docker compose exec -T app mkdir -p /var/lib/synestia/backups && docker compose exec -T app synestia-server backup --out /var/lib/synestia/backups/verificacao.synbak; echo "backup exit=$?"; docker compose stop app && docker compose run --rm -T app restore --from /var/lib/synestia/backups/verificacao.synbak; echo "restore exit=$?"; docker compose up -d --no-build --wait app && curl -sS --retry 15 --retry-connrefused --retry-delay 2 http://127.0.0.1:8080/healthz; echo; docker compose down
```

### Evidências

- `administration-unit-tests.txt` (automática, da verificação)
  - Título: Regras do backup testadas no domínio e na aplicação
  - Prova: o backup fica velho depois de 7 dias, o arquivo cifrado recusa chave errada e adulteração, e a falta de espaço mantém o backup anterior (RN-17, RF-66, CB-18).
  - Trecho: as linhas `test administration::domain::backup_status::tests::backup_made_8_days_ago_is_stale ... ok`, `test administration::application::create_backup::tests::disk_full_keeps_previous_backup_and_removes_partial ... ok`, `test administration::interface::cli::tests::disk_full_exits_with_code_1_and_clear_message ... ok` e `test result: ok.`.
  - Falha: `FAILED` ou `test result: FAILED`.
  - Requer: `apps/server/src/administration/domain/backup_status.rs`, `apps/server/src/administration/application/create_backup.rs`
- `administration-integration-tests.txt` (automática, da verificação)
  - Título: Backup e restauração pelo binário contra PostgreSQL
  - Prova: o `backup` e o `restore` devolvem as mesmas linhas e os mesmos arquivos, usam o mesmo arquivo de chave do `identity` (TASK-06), recusam restaurar com a instância no ar ou com a chave errada, e o estado, servido só à conta autenticada, mostra o backup de 8 dias como velho (RF-65, RF-66, CT-36).
  - Trecho: `backup_and_restore_bring_back_rows_and_files ... ok`, `backup_reads_the_identity_key_file ... ok`, `backup_status_is_served_to_signed_in_account ... ok`, `backup_status_is_stale_eight_days_after_last_backup ... ok` e dois `test result: ok.`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
  - Requer: `apps/server/tests/administration_backup_restore.rs`, `apps/server/tests/administration_backup_status.rs`
- `backup-restore-docker.txt` (automática, da verificação)
  - Título: Backup e restauração com um comando na imagem Docker
  - Prova: na instância do `docker-compose.yml`, um comando faz o backup e outro restaura com o app parado, e a instância volta saudável (RF-66, CT-36).
  - Trecho: `backup concluído: /var/lib/synestia/backups/verificacao.synbak`, `backup exit=0`, `restauração concluída`, `restore exit=0` e `{"status":"ok","database":"ok"}`.
  - Falha: `backup exit=1`, `restore exit=1`, `erro: ...` ou `curl: (7)`.
  - Requer: `apps/server/src/administration/interface/cli.rs`
