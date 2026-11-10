### Concluída quando

- [ ] O simulado em modo prova tem prazo contado no servidor, não entrega dicas nem gabarito e aceita marcar questões (RF-53).

  > Como comprovar: em `simulado-tentativas.txt`, ver aprovados `exam_mode_has_deadline_and_no_hints` e `exam_mode_never_exposes_the_answer_key`; em `simulado-dominio.txt`, `exam_mode_deadline_is_start_plus_duration`.

- [ ] O simulado em modo treino traz as dicas e a resolução e não tem prazo (RF-54).

  > Como comprovar: em `simulado-tentativas.txt`, ver aprovados `practice_mode_has_hints_and_no_deadline` e `practice_attempt_never_expires`.

- [ ] Ao salvar as respostas, o servidor devolve quantas questões estão em branco e quantas estão marcadas, para a confirmação da entrega (RF-57).

  > Como comprovar: em `simulado-tentativas.txt`, ver aprovado `saving_answers_returns_blank_and_marked_counts`; em `simulado-dominio.txt`, `counts_blank_and_marked_questions`.

- [ ] Com o navegador fechado no meio da prova, o tempo continua no servidor: ao voltar, a tentativa retoma com o tempo restante ou aparece entregue se o prazo acabou (CB-15).

  > Como comprovar: em `simulado-tentativas.txt`, ver aprovados `reopening_resumes_with_the_remaining_time` e `reopening_after_the_deadline_shows_the_automatic_submission`.

- [ ] Quando o tempo acaba, o simulado em modo prova é entregue automaticamente, com o horário do prazo, e não aceita mais respostas (RF-58, CT-32).

  > Como comprovar: em `simulado-tentativas.txt`, ver aprovado `saving_after_the_deadline_returns_attempt_expired` (resposta `attempt_expired`); em `simulado-resultado.txt`, `submit_after_the_deadline_is_automatic_at_the_deadline`.

- [ ] O resultado mostra os acertos por área com o peso de cada uma, começando pela área que mais precisa melhorar, e lista as erradas com o gabarito (RF-59).

  > Como comprovar: abrir `simulado-resultado.txt` e ver os 5 testes aprovados, entre eles `submit_returns_score_by_area_with_weights` e `submit_orders_areas_by_what_to_improve_first`.

- [ ] As três rotas de simulado estão no OpenAPI, e o código passa no `clippy` e no `fmt` sem avisos.

  > Como comprovar: abrir `simulado-rotas.txt` e ver as três rotas; rodar a Verificação e ver `clippy` e `fmt` sem nenhuma mensagem.
