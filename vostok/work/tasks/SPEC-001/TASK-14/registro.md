## Registro de execução

| # | Data | Etapa | Resultado | Detalhe |
|---|---|---|---|---|
| 1 | 2026-11-11 | início | in_progress | aprovada em 2026-11-10T23:41:03Z; modelo: claude-opus-5-5 |
| 2 | 2026-11-11 | baseline | coletado | 5 comando(s); códigos de saída: 0, 0, 0, 0, 0 |
| 3 | 2026-11-11 | ajuste | in_progress | Mudar: Cargo.lock e .sqlx/; Ler: secret_box.rs sem a derivação; passo 7: chave de 64 hex exigida pelo backup; passo 9: portas com impl Future + Send; passo 10: DiskFull convertido no CreateBackup::run; passo 13: tar sem a chave e sem pastas .partial; passo 14: PgBackupLog::new público e LockError::Database; passo 16: From<LockError> for ServeError; passo 17: app.data_dir.path(); passo 18: merge encadeado; passo 20: .sqlx/ com cargo sqlx prepare |
| 4 | 2026-11-11 | ajuste | in_progress | Mudar: application/backup_fakes.rs e infrastructure/encrypted_archive_tests.rs criados pelo limite de 200 linhas; tecnico.md com o Ajuste 3 |
| 5 | 2026-11-11 | ajuste | in_progress | Verificação: o app volta com docker compose up -d --no-build --wait app antes do curl do /healthz; tecnico.md com o Ajuste 4 |
| 6 | 2026-11-11 | evidências antecipadas | geradas | 3 evidências; a conferir: EV-01 administration-unit-tests.txt, EV-02 administration-integration-tests.txt, EV-03 backup-restore-docker.txt |
| 7 | 2026-11-11 | execução | executed | evidências antecipadas geradas sem erro |
| 8 | 2026-11-11 | conferência | usuário | EV-01 administration-unit-tests.txt conferida pelo usuário (sha256 016584ec) |
| 9 | 2026-11-11 | conferência | usuário | EV-02 administration-integration-tests.txt conferida pelo usuário (sha256 e1211a1b) |
| 10 | 2026-11-11 | conferência | usuário | EV-03 backup-restore-docker.txt conferida pelo usuário (sha256 9bb177f3) |
| 11 | 2026-11-11 | testes | passed | Verificação sem falhas; saída em validation/tests.out |
| 12 | 2026-11-11 | regressão | passed | 3 comando(s) iguais ao baseline; 1 com acréscimo; 1 mudança(s) esperada(s) |
| 13 | 2026-11-11 | evidências | pending | evidência sem conferência humana; mudou: EV-01 administration-unit-tests.txt, EV-02 administration-integration-tests.txt, EV-03 backup-restore-docker.txt |
| 14 | 2026-11-11 | conferência | usuário | EV-01 administration-unit-tests.txt conferida pelo usuário (sha256 3e99022e) |
| 15 | 2026-11-11 | conferência | usuário | EV-02 administration-integration-tests.txt conferida pelo usuário (sha256 f08c7e51) |
| 16 | 2026-11-11 | conferência | usuário | EV-03 backup-restore-docker.txt conferida pelo usuário (sha256 9b63350b) |
| 17 | 2026-11-11 | evidências | passed | 3 evidência(s) em TASK-14/evidencias/ |
| 18 | 2026-11-11 | conclusão | done | testes, regressão e evidências passed; critérios de conclusão marcados |

## Histórico de ajustes

| # | Data | Origem | Resumo |
|---|---|---|---|
| 1 | 2026-11-10 | agente | Build da imagem separado num comando da Verificação; backup-restore-docker.txt sobe o contêiner pronto, sem tempo-limite |
| 2 | 2026-11-11 | agente | Mudar: Cargo.lock e .sqlx/; Ler: secret_box.rs sem a derivação; passo 7: chave de 64 hex exigida pelo backup; passo 9: portas com impl Future + Send; passo 10: DiskFull convertido no CreateBackup::run; passo 13: tar sem a chave e sem pastas .partial; passo 14: PgBackupLog::new público e LockError::Database; passo 16: From<LockError> for ServeError; passo 17: app.data_dir.path(); passo 18: merge encadeado; passo 20: .sqlx/ com cargo sqlx prepare |
| 3 | 2026-11-11 | agente | Mudar: application/backup_fakes.rs e infrastructure/encrypted_archive_tests.rs criados pelo limite de 200 linhas; tecnico.md com o Ajuste 3 |
| 4 | 2026-11-11 | agente | Verificação: o app volta com docker compose up -d --no-build --wait app antes do curl do /healthz; tecnico.md com o Ajuste 4 |
