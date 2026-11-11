### Concluída quando

- [x] O `backup` grava o banco e os arquivos num único arquivo cifrado, e o `restore` traz tudo de volta igual, cada um com um único comando (RF-66, CT-36).

  > Como comprovar: abrir `administration-integration-tests.txt` e ver `backup_and_restore_bring_back_rows_and_files ... ok`; abrir `backup-restore-docker.txt` e ver `backup exit=0`, `restore exit=0` e o `/healthz` com `"ok"`.

- [x] A restauração só acontece com a instância parada e com a chave certa, e não altera nada quando recusa (RF-66).

  > Como comprovar: em `administration-integration-tests.txt`, ver `restore_refuses_while_instance_is_running` e `restore_refuses_wrong_key_without_touching_database` com `ok`.

- [x] Sem espaço em disco, o backup falha com código diferente de zero e mensagem clara, e o backup anterior continua lá (CB-18).

  > Como comprovar: em `administration-unit-tests.txt`, ver `disk_full_keeps_previous_backup_and_removes_partial` e `disk_full_exits_with_code_1_and_clear_message` com `ok`.

- [x] A administração consulta o estado do último backup só com a sessão autenticada, e um backup de 8 dias atrás aparece como velho (RF-65, CT-36).

  > Como comprovar: em `administration-integration-tests.txt`, ver `backup_status_is_stale_eight_days_after_last_backup`, `backup_status_requires_session` e `backup_status_is_served_to_signed_in_account` com `ok`; rodar `cargo run -q -p synestia-server -- openapi` e ver o caminho `/api/v1/admin/backup-status`.

- [x] O backup usa o mesmo arquivo de chave, no mesmo formato, que o login usa para guardar o segredo do 2FA, sem pedir outra chave (RF-66).

  > Como comprovar: em `administration-integration-tests.txt`, ver `backup_reads_the_identity_key_file` com `ok`; em `administration-unit-tests.txt`, ver `reads_64_hex_chars_without_newline` com `ok`.
