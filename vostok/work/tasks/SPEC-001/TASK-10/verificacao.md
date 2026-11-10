### Baseline

- `cargo test -p synestia-server --lib -- identity:: content:: 2>&1 | grep '^test ' | sort`
- `cargo test -p synestia-server --test identity_setup --test content_import --test content_catalog 2>&1 | grep '^test ' | sort`
- `cargo clippy -p synestia-server --all-targets -- -D warnings 2>&1 | grep -cE '^(warning|error)'`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print('\n'.join(sorted(json.load(sys.stdin)['paths'])))"` (muda): a tarefa acrescenta `/api/v1/themes`, `/api/v1/topics/{id}`, `/api/v1/lessons/{id}/progress`, `/api/v1/questions/{id}/answers`, `/api/v1/mistake-logs`, `/api/v1/daily-mission` e `/api/v1/daily-mission/items/{id}/swap`

### Verificação

```bash
cargo fmt --all -- --check
cargo clippy -p synestia-server --all-targets -- -D warnings
# evidência: study-unit.txt
cargo test -p synestia-server --lib study::
# evidência: study-mistake-log.txt
cargo test -p synestia-server --test study_mistake_log
# evidência: study-progress-mission.txt
cargo test -p synestia-server --test study_progress --test study_daily_mission --test study_catalog
```

### Evidências

- `study-unit.txt` (automática, da verificação)
  - Título: Regras do caderno, do domínio e da missão
  - Prova: as regras puras do estudo passam com relógio fixo: volta em 1, 3 e 7 dias (RF-46, RN-09), dicas 1 e 2 sem erro e dica 3 no caderno (RF-45, RN-05), motivo ligado à dica (RN-07), faixas de domínio de começando a firme (RF-27, RN-10, CT-16), tempos pela média ou pelo padrão (RF-25) e missão completa e curta (RF-22, RF-24).
  - Trecho: `test study::application::mastery_query::tests::topic_goes_from_starting_to_practicing_to_firm ... ok`, `test study::domain::mistake_schedule::tests::success_moves_to_three_then_seven_days ... ok`, `test study::domain::mission::tests::short_mission_fits_ten_minutes ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
- `study-mistake-log.txt` (automática, da verificação)
  - Título: Caderno de erros registra e agenda as voltas
  - Prova: contra um PostgreSQL real, o erro e a dica 3 viram entradas com a questão, a resposta, o motivo e o tópico (RF-45, CB-14), duas questões geram duas entradas, a de "qual conta" começando pela dica 2 (CT-27), e o refazer certo leva a entrada a 3 e 7 dias até ser superada (RF-46).
  - Trecho: `test two_mistakes_create_two_entries ... ok`, `test correct_redo_advances_entry_to_three_then_seven_days ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
- `study-progress-mission.txt` (automática, da verificação)
  - Título: Progresso retomado, missão do dia e domínio
  - Prova: o progresso volta no passo salvo (RF-20), a missão lista revisões, lição e questões com tempo estimado (RF-22, RF-25), a troca de item e a versão curta funcionam (RF-23, RF-24), o dia segue o fuso da conta (RN-12) e os temas saem com a faixa de domínio (RF-27).
  - Trecho: `test lesson_progress_resumes_at_saved_step ... ok`, `test swap_replaces_lesson_with_another_lesson ... ok`, `test short_mission_fits_ten_minutes ... ok`, `test themes_list_topics_with_mastery_band ... ok` e três linhas `test result: ok`.
  - Falha: `FAILED`, `panicked` ou um `test result: FAILED`.
