### Concluída quando

- [ ] Hoje mostra os dias até a data-alvo, calculados no fuso do usuário, atualiza quando a data muda e esconde a contagem sem data ou com ela passada (RF-21, CT-08).

  > Como comprovar: abrir `today-tests.txt` e ver `✓ computes the day in the user time zone`, `✓ updates the countdown when the date changes`, `✓ hides the countdown without a target date` e `✓ hides the countdown with a past target date`; comparar os prints `hoje-360-claro.png` ("Faltam 26 dias") e `hoje-sem-data-360-escuro.png` (sem número).

- [ ] A missão lista as revisões, o próximo passo de estudo e as questões, com o tempo estimado de cada item e o total (RF-22, RF-25, CT-15).

  > Como comprovar: abrir o print `hoje-360-claro.png` e ver os três itens com "cerca de N min" e o total "cerca de 31 min"; em `today-tests.txt`, ver `✓ lists the items with the estimated time` e `✓ sums the total from the items`.

- [ ] Um item da missão pode ser trocado por outro do mesmo tipo (RF-23, CT-15).

  > Como comprovar: abrir `today-tests.txt` e ver `✓ swaps an item for another of the same kind` e `✓ swaps the item through the API`.

- [ ] A missão curta, de cerca de 10 minutos, pode ser escolhida e desfeita (RF-24, CT-15).

  > Como comprovar: abrir o print `hoje-curta-360-claro.png` e ver "cerca de 10 min" e "Voltar para a missão completa"; em `today-tests.txt`, ver `✓ asks the API for the short mission`.

- [ ] "Continuar de onde parou" mostra a lição em andamento com o passo e leva a ela (RF-26, CT-14).

  > Como comprovar: abrir `today-tests.txt` e ver `✓ shows the lesson in progress with its step` e `✓ sends the resume card to the lesson in progress`; no print `hoje-360-claro.png`, ver "passo 4 de 7".

- [ ] A tela tem os estados vazio, carregando e erro, com texto explicativo e ação, e nenhuma mensagem de cobrança por missão incompleta (RF-22).

  > Como comprovar: abrir os prints `hoje-vazio-360-claro.png`, `hoje-carregando-360-claro.png` e `hoje-erro-1280-claro.png` e ver "Nada para hoje ainda", o skeleton e "Tentar de novo"; em `today-tests.txt`, ver `✓ shows the finished mission without any warning`.

- [ ] A tela funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-21, RF-22).

  > Como comprovar: comparar `hoje-360-claro.png` e `hoje-1280-escuro.png` e ver no log do Playwright os sete testes passando, sem violação.
