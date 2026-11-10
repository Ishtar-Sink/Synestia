### Concluída quando

- [ ] O progresso da lição é salvo a cada passo, nunca volta para trás e é retomado exatamente no passo salvo, com a lição em andamento oferecida para continuar (RF-20).

  > Como comprovar: abrir `study-progress-mission.txt` e ver `lesson_progress_resumes_at_saved_step`, `progress_never_moves_backwards` e `progress_rejects_step_outside_lesson` com `ok`.

- [ ] A missão do dia junta as revisões pendentes, o próximo passo de estudo e questões do tópico em andamento, e sem data-alvo fica só com as revisões e o próximo passo (RF-22).

  > Como comprovar: em `study-progress-mission.txt`, ver `daily_mission_has_items_with_estimates` e `mission_without_target_date_has_only_reviews_and_next_step` com `ok`.

- [ ] Um item da missão pode ser trocado por outro do mesmo tipo, e a revisão, que não tem substituto, é recusada sem erro de sistema (RF-23).

  > Como comprovar: em `study-progress-mission.txt`, ver `swap_replaces_lesson_with_another_lesson` e `review_item_is_not_swappable` com `ok`.

- [ ] A versão curta da missão soma até 10 minutos (RF-24).

  > Como comprovar: em `study-progress-mission.txt`, ver `short_mission_fits_ten_minutes` com `ok`; em `study-unit.txt`, ver `short_mission_truncates_reviews_to_budget` com `ok`.

- [ ] O tempo de cada item vem da média do próprio usuário a partir de 3 registros e, antes disso, do padrão de 12 minutos por lição, 3 por questão e 45 segundos por cartão (RF-25).

  > Como comprovar: em `study-unit.txt`, ver `estimate_uses_defaults_without_history` e `estimate_uses_own_average_after_three_samples` com `ok`.

- [ ] Os temas e tópicos saem com o domínio em faixas, e um tópico passa de começando a praticando e a firme pela regra RN-10 (RF-27, CT-16).

  > Como comprovar: em `study-unit.txt`, ver `topic_goes_from_starting_to_practicing_to_firm` e os testes de `mastery` com `ok`; em `study-progress-mission.txt`, ver `themes_list_topics_with_mastery_band` com `ok`.

- [ ] Errar uma questão ou abrir a dica 3 registra no caderno a questão, a resposta dada, o motivo e o tópico, e as dicas 1 e 2 não contam como erro (RF-45, CT-27).

  > Como comprovar: abrir `study-mistake-log.txt` e ver `wrong_answer_with_reason_creates_entry_due_in_one_day`, `third_hint_creates_entry_without_failure`, `first_two_hints_do_not_create_entry` e `two_mistakes_create_two_entries` com `ok`.

- [ ] Cada entrada do caderno volta em 1, 3 e 7 dias, é superada depois da terceira volta certa e recomeça em 1 dia depois de um novo erro (RF-46, CT-27).

  > Como comprovar: em `study-mistake-log.txt`, ver `correct_redo_advances_entry_to_three_then_seven_days` e `wrong_redo_restarts_entry` com `ok`.

- [ ] O código passa em `cargo fmt` e em `cargo clippy -- -D warnings`, sem `unwrap` nem `expect` fora dos testes e sem arquivo acima de 200 linhas.

  > Como comprovar: rodar a Verificação e ver os dois primeiros comandos sem saída de erro; rodar `wc -l apps/server/src/study/*/*.rs` e ver todos abaixo de 200.
