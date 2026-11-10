### Concluída quando

- [ ] A revisão agenda com o `ts-fsrs` e mostra, nas quatro notas, o próximo intervalo de cada uma (RF-49, CT-28).

  > Como comprovar: abrir `review-tests.txt` e ver `✓ shows the four ts-fsrs intervals with a fixed clock` e `✓ shows the interval on each of the four ratings`; no print `revisao-notas-360-claro.png`, ver o intervalo embaixo de cada nota.

- [ ] A prévia de um cartão já revisado parte do momento da última revisão que o servidor devolve, e o cartão novo parte do zero (RF-49, CT-28).

  > Como comprovar: abrir `review-tests.txt` e ver `✓ uses last_reviewed_at as the last review of the card` e `✓ builds an empty card for a new card`.

- [ ] Cada nota é enviada com o momento do relógio injetado (CT-28).

  > Como comprovar: abrir `review-tests.txt` e ver `✓ sends the rating with the injected clock time`.

- [ ] O intervalo nunca passa da véspera da prova, e o botão mostra "antes da prova" quando o limite atua; sem data-alvo ou com ela passada, não há limite (RF-50, CT-29).

  > Como comprovar: abrir `review-tests.txt` e ver `✓ limits the interval to the eve of the exam`, `✓ does not limit with a past target date` e `✓ marks before the exam when the limit applies 5 days ahead`; no print `revisao-notas-360-claro.png`, ver "antes da prova" num dos botões.

- [ ] A revisão termina com o resumo de cartões, tempo e data da próxima revisão (RF-52, CT-28).

  > Como comprovar: abrir o print `revisao-resumo-360-claro.png` e ver "Revisão feita", o número de cartões, os minutos e a próxima revisão; em `review-tests.txt`, ver `✓ ends with the summary of cards, time and next review`.

- [ ] A tela tem os estados vazio, carregando e erro, com texto explicativo e ação (RF-49).

  > Como comprovar: abrir os prints `revisao-vazio-360-claro.png`, `revisao-carregando-360-escuro.png` e `revisao-erro-1280-claro.png` e ver "Nenhum cartão para hoje", o skeleton e o botão "Tentar de novo".

- [ ] A tela funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-49).

  > Como comprovar: comparar `revisao-notas-360-claro.png` e `revisao-notas-1280-escuro.png` (duas colunas de notas no celular, quatro no computador) e ver no log do Playwright os seis testes passando, sem violação.

- [ ] A virada do cartão dura até 320 ms e vira troca direta com movimento reduzido (RF-49).

  > Como comprovar: abrir `review-tests.txt` e ver `✓ skips the flip with reduced motion`.
