### Baseline

- `cargo test -p synestia-server --lib 2>&1 | grep '^test ' | grep -v '^test result' | sort`
- `cargo test -p synestia-server --test study_catalog --test study_daily_mission --test study_progress 2>&1 | grep '^test ' | grep -v '^test result' | sort`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print(chr(10).join(sorted(json.load(sys.stdin)['paths'])))"` (muda): a tarefa acrescenta `/api/v1/reviews` e `/api/v1/reviews/due`
- `cargo clippy -p synestia-server --all-targets -- -D warnings 2>&1 | grep -E '^(warning|error)' | sort`

### Verificação

```bash
# evidência: revisao-dominio.txt
cargo test -p synestia-server --lib review::
# evidência: revisao-log-imutavel.txt
cargo test -p synestia-server --test review_logs
# evidência: revisao-cartoes-devidos.txt
cargo test -p synestia-server --test review_due_cards
# evidência: revisao-estudo.txt
cargo test -p synestia-server --test review_study_progress
cargo test -p synestia-server --test study_catalog --test study_daily_mission --test study_progress
# evidência: revisao-rotas.txt
cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print(chr(10).join(p for p in sorted(json.load(sys.stdin)['paths']) if '/reviews' in p))"
cargo clippy -p synestia-server --all-targets -- -D warnings
cargo fmt --all -- --check
```

Resultado esperado: `test result: ok` em todos os `cargo test`, com os 15 testes de domínio e os 16 de integração listados nos passos 3 a 10, e os testes `study_*` da TASK-10 ainda passando com o adaptador real; as rotas `/api/v1/reviews` e `/api/v1/reviews/due` no OpenAPI; `clippy` e `fmt` sem mensagens.

### Evidências

- `revisao-dominio.txt` (automática, da verificação)
  - Título: Corte na véspera da prova e validação da revisão
  - Prova: o domínio corta o intervalo na véspera da data-alvo, ignora a data já passada, recusa nota e estado FSRS inválidos e mede o ritmo entre revisões (RF-50, CB-11, CB-12).
  - Trecho: `test review::domain::target_date_cap::tests::caps_due_at_on_the_eve_of_the_target_date ... ok`, `... ignores_past_target_date ... ok`, `... review_pace::tests::gaps_above_five_minutes_are_dropped ... ok` e `test result: ok. 15 passed`.
  - Falha: `FAILED` num teste de `target_date_cap` com o `due_at` esperado e o recebido.
  - Requer: `apps/server/src/review/domain/target_date_cap.rs`, `apps/server/src/review/domain/rating.rs`, `apps/server/src/review/domain/review_entry.rs`, `apps/server/src/review/domain/review_pace.rs`
- `revisao-log-imutavel.txt` (automática, da verificação)
  - Título: Log de revisões gravado e imutável
  - Prova: cada revisão grava item, nota de 1 a 4 e momento num log que o banco não deixa alterar nem apagar; o reenvio não duplica; a data-alvo corta o intervalo e a data passada não corta (RF-50, RF-51, CT-28, CB-11, CB-12).
  - Trecho: `test records_one_log_per_rating ... ok`, `test log_rows_cannot_be_updated_or_deleted ... ok`, `test caps_due_at_on_the_eve_of_the_target_date ... ok`, `test past_target_date_does_not_cap ... ok` e `test result: ok. 7 passed`.
  - Falha: `FAILED` em `log_rows_cannot_be_updated_or_deleted` (o `UPDATE` passou) ou em `records_one_log_per_rating` (linhas faltando).
  - Requer: `apps/server/tests/review_logs.rs`, `apps/server/src/review/interface/routes.rs`
- `revisao-cartoes-devidos.txt` (automática, da verificação)
  - Título: Cartões devidos seguem o relógio do servidor
  - Prova: com o relógio injetado, o cartão revisado some até a data agendada e volta quando ela chega, com o estado FSRS e o `last_reviewed_at` de que o `ts-fsrs` do cliente precisa (CT-28).
  - Trecho: `test shows_the_card_again_when_the_clock_reaches_due_at ... ok`, `test due_card_carries_last_reviewed_at ... ok` e `test result: ok. 5 passed`.
  - Falha: `FAILED` em `hides_a_reviewed_card_until_due_at`, em `shows_the_card_again_when_the_clock_reaches_due_at` ou em `due_card_carries_last_reviewed_at`.
  - Requer: `apps/server/tests/review_due_cards.rs`, `apps/server/src/review/application/list_due_cards.rs`
- `revisao-estudo.txt` (automática, da verificação)
  - Título: Domínio em faixas e missão do dia veem as revisões
  - Prova: com o adaptador real da porta da TASK-10, o tópico passa de começando a praticando com a primeira revisão e a firme com todos os cartões a 21 dias ou mais (RN-10, CT-16), e a missão do dia conta os cartões devidos e os traz de volta quando vencem (RF-22, CT-28).
  - Trecho: `test topic_band_becomes_firm_when_every_card_reaches_21_days ... ok`, `test daily_mission_counts_due_cards_from_review ... ok` e `test result: ok. 4 passed`.
  - Falha: `FAILED` com `starting` no lugar de `practicing`, ou a missão sem o item de revisão.
  - Requer: `apps/server/tests/review_study_progress.rs`, `apps/server/src/review/infrastructure/pg_review_progress.rs`
- `revisao-rotas.txt` (automática, da verificação)
  - Título: Rotas de revisão publicadas no OpenAPI
  - Prova: o contrato da spec para a revisão está no OpenAPI gerado, base dos tipos da TASK-21 ([project/api-02]).
  - Trecho: as linhas `/api/v1/reviews` e `/api/v1/reviews/due`.
  - Falha: saída vazia ou só uma das rotas.
  - Requer: `apps/server/src/review/interface/routes.rs`
