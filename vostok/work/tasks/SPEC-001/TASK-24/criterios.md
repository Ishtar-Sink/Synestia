### Concluída quando

- [ ] O editor estima as linhas pelo número de palavras, com 10 a 12 por linha, contra o limite da proposta (RF-61, CT-34).

  > Como comprovar: abrir o print `redacao-editor-360-claro.png` e ver "≈ 20 de 18–30 linhas" para 220 palavras; em `essay-tests.txt`, ver `✓ estimates about 20 lines for 220 words at 11 per line` e `✓ recounts when the words per line change`.

- [ ] Abaixo de 18 ou acima de 30 linhas, o contador avisa em tom neutro, sem bloquear o salvamento (CB-17).

  > Como comprovar: abrir o print `redacao-abaixo-360-escuro.png` e ver "abaixo do mínimo da proposta" sem cor de erro; em `essay-tests.txt`, ver `✓ warns neutrally below 18 and above 30 lines without blocking the save`.

- [ ] O esqueleto de 4 parágrafos liga e desliga, com a função de cada parágrafo (RF-62, CT-34).

  > Como comprovar: abrir os prints `redacao-editor-360-claro.png` e `redacao-editor-1280-escuro.png` e ver os 4 parágrafos; em `essay-tests.txt`, ver `✓ toggles the four paragraph skeleton`.

- [ ] O rascunho é salvo no servidor a cada pausa na digitação e continua igual depois de recarregar a página (RF-63, CT-34).

  > Como comprovar: abrir o print `redacao-recarregada-360-claro.png` e ver o mesmo texto depois do `reload`; em `essay-tests.txt`, ver `✓ saves after a pause of 1.5 s without typing`, `✓ sends the draft to the server after a pause` e `✓ keeps the draft after reloading the page`.

- [ ] As propostas importadas aparecem na lista, e o editor mostra a proposta com os textos de apoio e os limites de linhas (RF-61).

  > Como comprovar: abrir `essay-prompts-api.txt` e ver `test lists_the_essay_prompts_of_the_package ... ok` e `test returns_the_essay_prompt_with_support_texts ... ok`; em `essay-tests.txt`, ver `✓ lists the prompts with their line limits`.

- [ ] As telas têm os estados vazio, carregando e erro, e funcionam a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-61).

  > Como comprovar: abrir os prints `redacao-lista-vazia-360-claro.png`, `redacao-carregando-360-claro.png` e `redacao-erro-1280-claro.png` e ver o texto explicativo, o skeleton e "Tentar de novo"; ver no log do Playwright os sete testes passando, sem violação.
