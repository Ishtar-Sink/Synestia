### Baseline

- `cargo test -p synestia-server --lib 2>&1 | grep '^test ' | grep -v '^test result' | sort`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print(chr(10).join(sorted(json.load(sys.stdin)['paths'])))"`
- `cargo clippy -p synestia-server --all-targets -- -D warnings 2>&1 | grep -E '^(warning|error)' | sort`

### Verificação

```bash
# evidência: simulado-dominio.txt
cargo test -p synestia-server --lib exams::
# evidência: simulado-tentativas.txt
cargo test -p synestia-server --test exams_attempts
# evidência: simulado-resultado.txt
cargo test -p synestia-server --test exams_result
# evidência: simulado-rotas.txt
cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print(chr(10).join(p for p in sorted(json.load(sys.stdin)['paths']) if '/mock-exam' in p))"
cargo clippy -p synestia-server --all-targets -- -D warnings
cargo fmt --all -- --check
```

Resultado esperado: `test result: ok` nos três `cargo test`, com os 14 testes de domínio e os 14 de integração listados nos passos 3 a 8; as três rotas de simulado no OpenAPI; `clippy` e `fmt` sem mensagens.

### Evidências

- `simulado-dominio.txt` (automática, da verificação)
  - Título: Regras do tempo, da folha e do resultado por área
  - Prova: o prazo do modo prova conta do início no servidor, o modo treino não tem prazo, a tentativa vencida é entregue no prazo como automática, a folha conta brancas e marcadas e o resultado pondera cada área e começa pelo que melhorar (RF-53, RF-54, RF-57, RF-58, RF-59, CB-15).
  - Trecho: `... expired_attempt_is_submitted_automatically_at_the_deadline ... ok`, `... counts_blank_and_marked_questions ... ok`, `... orders_areas_by_weighted_points_lost ... ok` e `test result: ok. 14 passed`.
  - Falha: `FAILED` num desses testes, com o valor esperado e o recebido.
  - Requer: `apps/server/src/exams/domain/attempt.rs`, `apps/server/src/exams/domain/answer_sheet.rs`, `apps/server/src/exams/domain/area_score.rs`
- `simulado-tentativas.txt` (automática, da verificação)
  - Título: Tentativa em prova e em treino, com tempo no servidor
  - Prova: o modo prova tem prazo e não mostra dicas nem gabarito, o modo treino tem dicas e não expira, a tentativa retoma com o tempo restante depois de fechar o navegador e é entregue automaticamente quando o tempo acaba (RF-53, RF-54, RF-57, RF-58, CT-32, CB-15).
  - Trecho: `test reopening_resumes_with_the_remaining_time ... ok`, `test reopening_after_the_deadline_shows_the_automatic_submission ... ok`, `test saving_after_the_deadline_returns_attempt_expired ... ok` e `test result: ok. 9 passed`.
  - Falha: `FAILED` com o `remaining_seconds` ou o `status` diferente do esperado.
  - Requer: `apps/server/tests/exams_attempts.rs`, `apps/server/src/exams/interface/routes.rs`
- `simulado-resultado.txt` (automática, da verificação)
  - Título: Resultado por área com os pesos do pacote
  - Prova: a entrega devolve acertos e peso de cada área, na ordem do que melhorar primeiro, a lista das erradas com o gabarito, e a entrega depois do prazo fica registrada como automática (RF-58, RF-59, CT-32).
  - Trecho: `test submit_returns_score_by_area_with_weights ... ok`, `test submit_orders_areas_by_what_to_improve_first ... ok` e `test result: ok. 5 passed`.
  - Falha: `FAILED` com o `weighted_score` ou a ordem das áreas diferente.
  - Requer: `apps/server/tests/exams_result.rs`, `apps/server/src/exams/application/submit_attempt.rs`
- `simulado-rotas.txt` (automática, da verificação)
  - Título: Rotas de simulado publicadas no OpenAPI
  - Prova: o contrato da spec para o simulado está no OpenAPI gerado, base dos tipos da TASK-23 ([project/api-02]).
  - Trecho: as linhas `/api/v1/mock-exam-attempts/{id}`, `/api/v1/mock-exam-attempts/{id}/submit` e `/api/v1/mock-exams/{id}/attempts`.
  - Falha: saída vazia ou faltando uma das três rotas.
  - Requer: `apps/server/src/exams/interface/routes.rs`
