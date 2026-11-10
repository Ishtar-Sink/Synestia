### Concluída quando

- [ ] Cada revisão fica gravada num log com o cartão, a nota de 1 a 4 e o momento, e o banco recusa alterar ou apagar uma linha do log (RF-51, CT-28).

  > Como comprovar: abrir `revisao-log-imutavel.txt` e ver aprovados `records_one_log_per_rating` e `log_rows_cannot_be_updated_or_deleted`.

- [ ] Reenviar a mesma revisão não cria uma segunda linha no log (RF-51).

  > Como comprovar: em `revisao-log-imutavel.txt`, ver aprovado `resending_the_same_review_does_not_duplicate`.

- [ ] Um intervalo que passaria da data-alvo é cortado na véspera da prova, e a resposta avisa que o corte atuou (RF-50, CB-11).

  > Como comprovar: em `revisao-dominio.txt` e em `revisao-log-imutavel.txt`, ver aprovado `caps_due_at_on_the_eve_of_the_target_date`; na resposta do teste, `due_at` fica em 05/12 e `capped_by_target_date` é verdadeiro.

- [ ] Com a data-alvo já passada ou sem data-alvo, o intervalo do FSRS vale sem corte (RF-50, CB-12).

  > Como comprovar: em `revisao-dominio.txt`, ver aprovados `ignores_past_target_date` e `ignores_missing_target_date`; em `revisao-log-imutavel.txt`, `past_target_date_does_not_cap`.

- [ ] A lista de cartões devidos mostra os novos e os vencidos, esconde o revisado até a data agendada e o devolve quando o relógio chega nela (CT-28).

  > Como comprovar: abrir `revisao-cartoes-devidos.txt` e ver aprovados `lists_new_cards_as_due_before_any_review`, `hides_a_reviewed_card_until_due_at` e `shows_the_card_again_when_the_clock_reaches_due_at`.

- [ ] Cada cartão devido traz o momento da última revisão (`last_reviewed_at`), vazio nos cartões novos e atualizado a cada revisão, para o agendador do app calcular os intervalos (CT-28).

  > Como comprovar: em `revisao-cartoes-devidos.txt`, ver aprovados `due_card_carries_last_reviewed_at` e `lists_new_cards_as_due_before_any_review`.

- [ ] O domínio em faixas passa a usar as revisões reais: o tópico sai de "começando" com a primeira revisão e fica "firme" só com todos os cartões a 21 dias ou mais de estabilidade e nenhum erro aberto (RN-10, CT-16).

  > Como comprovar: abrir `revisao-estudo.txt` e ver aprovados `topic_band_moves_to_practicing_after_first_review` e `topic_band_becomes_firm_when_every_card_reaches_21_days`.

- [ ] A missão do dia mostra a revisão com o mesmo número de cartões da lista de devidos, marca a revisão como feita quando nada mais vence no dia e a traz de volta quando os cartões vencem (RF-22, CT-28).

  > Como comprovar: em `revisao-estudo.txt`, ver aprovados `daily_mission_counts_due_cards_from_review` e `daily_mission_brings_reviews_back_when_cards_fall_due`; os testes `study_*` da TASK-10 continuam passando na Verificação.

- [ ] As rotas `POST /api/v1/reviews` e `GET /api/v1/reviews/due` estão no OpenAPI, e o código passa no `clippy` e no `fmt` sem avisos.

  > Como comprovar: abrir `revisao-rotas.txt` e ver as duas rotas; rodar a Verificação e ver `clippy` e `fmt` sem nenhuma mensagem.
