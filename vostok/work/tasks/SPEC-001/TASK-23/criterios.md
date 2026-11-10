### Concluída quando

- [ ] A tela Simulados lista os simulados importados, com questões, tempo e áreas vindos do pacote (RF-53).

  > Como comprovar: abrir `mock-exam-list-api.txt` e ver `test lists_the_mock_exams_of_the_package ... ok`; em `mock-exam-tests.txt`, ver `✓ starts in the chosen mode`.

- [ ] O modo prova tem tempo, não tem dicas, permite marcar questões e é entregue no fim (RF-53, CT-30).

  > Como comprovar: abrir `mock-exam-tests.txt` e ver `✓ exam mode has a timer and no hints` e `✓ saves the answer and the mark`; no print `simulado-prova-360-claro.png`, ver o tempo, "Marcada para revisar" e nenhuma dica.

- [ ] O modo treino tem dicas e não tem tempo (RF-54, CT-31).

  > Como comprovar: abrir o print `simulado-treino-360-claro.png` e ver a dica sem a pílula do tempo; em `mock-exam-tests.txt`, ver `✓ practice mode has hints and no timer`.

- [ ] O cronômetro é o `Timer` da Vega, pode ser ocultado e anuncia os avisos de 30, 10 e 5 minutos numa região `aria-live` educada (RF-55, CT-32, CA-20).

  > Como comprovar: assistir a `simulado-cronometro.webm` e ver os avisos e o tempo oculto; em `mock-exam-tests.txt`, ver `✓ announces the 30, 10 and 5 minute warnings` e `✓ hides and shows the time`; e `✓ uses the Vega Timer`.

- [ ] A grade de questões mostra em branco, respondida e marcada num `BottomSheet` (RF-56, CT-30).

  > Como comprovar: abrir o print `simulado-grade-360-claro.png` e ver os três estados com ícone e texto; em `mock-exam-tests.txt`, ver `✓ shows the three states in the grid`.

- [ ] A entrega pede confirmação com o número de questões em branco e de marcadas (RF-57, CT-30).

  > Como comprovar: abrir o print `simulado-confirmar-360-escuro.png` e ver "2 em branco" e "1 marcada"; em `mock-exam-tests.txt`, ver `✓ confirms the submission with blank and marked counts`.

- [ ] O modo prova é entregue sozinho quando o tempo acaba, inclusive quando o servidor já entregou ou a tentativa expirou (RF-58, CT-32, CB-15).

  > Como comprovar: assistir a `simulado-cronometro.webm` até o fim e ver a tela de resultado; em `mock-exam-tests.txt`, ver `✓ submits by itself when the time is up`, `✓ opens the result when the server already submitted` e `✓ treats an expired attempt as submitted`.

- [ ] O resultado mostra acertos e peso por área e abre pelo que melhorar (RF-59, CT-33).

  > Como comprovar: abrir o print `simulado-resultado-360-claro.png` e ver "O que mais rende agora: Matemática" e "peso 2"; em `mock-exam-tests.txt`, ver `✓ keeps the server order, starting with what to improve`.

- [ ] Cada questão errada do resultado pergunta "onde você travou?" e é registrada no caderno de erros com o motivo, sem tom de perigo (RF-60, CT-33).

  > Como comprovar: abrir `mock-exam-tests.txt` e ver `✓ records the reason of a wrong question in the mistake log` e `✓ shows the question states without the danger tone`.

- [ ] As telas têm os estados vazio, carregando e erro, e funcionam a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-53, RF-59).

  > Como comprovar: abrir os prints `simulados-vazio-360-claro.png`, `simulado-carregando-360-claro.png` e `simulado-erro-1280-claro.png`, comparar `simulado-prova-360-claro.png` com `simulado-prova-1280-escuro.png` e ver no log do Playwright os dez testes passando, sem violação.
