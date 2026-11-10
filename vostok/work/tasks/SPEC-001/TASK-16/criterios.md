### Concluída quando

- [ ] A lição renderiza os 8 tipos de bloco: passo, pergunta intermediária, exemplo do cotidiano, conta armada, fórmula, armadilha, imagem ou tabela e "Agora você" (RF-29, CT-17).

  > Como comprovar: ver em `lesson-tests.txt` um `✓` por tipo em `LessonStep` e em `goes through all 8 block types and finishes`, e os prints `licao-cotidiano-360.png`, `licao-conta-armada-1280.png`, `licao-armadilha-360-escuro.png`, `licao-formula-resumo-1280-escuro.png`, `licao-tabela-360.png` e `licao-agora-voce-1280.png`.

- [ ] A pergunta intermediária libera o próximo passo só depois de respondida (RF-30, CT-18).

  > Como comprovar: ver `✓` em `blocks the next step until the question is answered` e `only shows the next step after the check question is answered`.

- [ ] Uma resposta errada mostra o porquê em tom neutro e oferece "Ver de novo este passo" e "Seguir" (RF-31, CT-18).

  > Como comprovar: ver `✓` em `offers see again and move on after a wrong answer` e `shows why in a neutral tone after a wrong answer`, e o print `licao-pergunta-erro-360.png` com os dois botões e nenhum vermelho.

- [ ] Os passos já feitos aparecem acima, em resumo (RF-32, CT-17).

  > Como comprovar: ver `✓` em `lists the summary of each completed step in order` e o print `licao-formula-resumo-1280-escuro.png` com a lista "Passos anteriores".

- [ ] O progresso é salvo a cada passo e a lição reabre exatamente no passo salvo (RF-20, CT-14).

  > Como comprovar: ver `✓` em `saves the progress on every step` e `resumes at the saved step with the previous steps summarized`, e o print `licao-retomada-360.png` com "4/9".

- [ ] A tela tem os estados carregando, erro (com "Tentar de novo") e vazio (lição sem passos), e uma falha ao salvar o progresso não trava a lição (persona, RF-68).

  > Como comprovar: ver `✓` em `shows a skeleton while loading`, `shows the error state with retry when the request fails` e `shows the empty state when the lesson has no steps`, e os prints `licao-carregando-1280.png` e `licao-erro-servidor-360-escuro.png`.

- [ ] A lição funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe, e o foco vai para o passo novo a cada avanço.

  > Como comprovar: o comando de print termina sem falha (ele confere axe e largura), os dez prints mostram a tela sem corte lateral, e `moves the focus to the new step` tem `✓`.

- [ ] Typecheck e lint do app sem erro nem warning, e os testes da base, da conta armada e das fórmulas continuam passando.

  > Como comprovar: rodar a Verificação e ver código de saída 0, e o baseline sem linha a menos.
