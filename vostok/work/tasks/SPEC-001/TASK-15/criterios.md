### Concluída quando

- [ ] Estudar lista os temas e os tópicos, cada tópico com a faixa de domínio (Começando, Praticando ou Firme) escrita e em pontos (RF-27).

  > Como comprovar: em `catalog-unit.txt`, `lists the themes with their topics` e `shows the mastery band of each topic` passam; os prints `estudar-360-claro.png` e `estudar-1280-escuro.png` mostram as três faixas.

- [ ] A faixa mostrada acompanha o domínio calculado pelo servidor e muda de Começando para Praticando e para Firme (CT-16).

  > Como comprovar: em `catalog-e2e.txt`, `shows the topic moving from starting to practicing to solid` passa.

- [ ] O tópico lista as lições em ordem, com o estado de cada uma, e as questões para praticar, e abre a lição e a questão em modo foco (RF-28).

  > Como comprovar: em `catalog-unit.txt`, `lists the lessons in order with their state`, `opens the lesson in focus mode from the list` e `shows the practice card with the question count` passam; os prints `topico-360-escuro.png` e `topico-1280-claro.png` mostram as lições e Praticar.

- [ ] As duas telas têm os estados vazio (com explicação), carregando e erro, e o tópico inexistente leva de volta a Estudar.

  > Como comprovar: abrir `estudar-vazio-360-escuro.png`, `estudar-carregando-1280-claro.png`, `estudar-erro-360-claro.png` e `topico-sem-conteudo-360-claro.png`; em `catalog-unit.txt`, `shows not found for an unknown topic` passa.

- [ ] As telas funcionam a 360 e a 1280 px, nos dois temas, por teclado, sem rolagem horizontal, sem violação de axe e sem o tom `danger`.

  > Como comprovar: em `catalog-e2e.txt`, `navigates by keyboard from Estudar to a topic` e `has no horizontal scroll at 360 px` passam; os 8 prints foram gravados (o spec falha com violação de axe); em `catalog-unit.txt`, `never uses the danger color` passa.
