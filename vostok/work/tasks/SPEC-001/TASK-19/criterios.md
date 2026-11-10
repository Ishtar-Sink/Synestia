### Concluída quando

- [ ] As dicas abrem em ordem, cada uma só depois da anterior, e as abertas continuam visíveis (RF-39, CT-24).

  > Como comprovar: ver `✓` em `offers only the first hint at start` e `opens the hints in order and keeps the opened ones visible` em `question-tests.txt`, e o print `questao-escada-360.png` com as dicas 1 e 2 abertas e só o botão da 3.

- [ ] A dica 3 mostra a resolução linha por linha, com um "Por quê?" recolhível em cada linha (RF-40, CT-24).

  > Como comprovar: ver `✓` em `keeps each why collapsed until opened` e o print `questao-resolucao-1280.png`.

- [ ] Depois de responder, a alternativa certa aparece em `success` e a escolhida errada em tom neutro como "sua resposta", sem `danger` (RF-41, CT-25).

  > Como comprovar: ver `✓` em `marks the right option as success and the wrong choice as neutral` e `never uses the danger tone`, e o print `questao-erro-motivo-360.png`.

- [ ] Depois de um erro, a questão pergunta onde o usuário travou, com os cinco motivos fixos (RF-42, CT-25).

  > Como comprovar: ver `✓` em `asks where the user got stuck with the five reasons` e `lists the five fixed reasons in order`.

- [ ] Fonte e ano aparecem sempre, e o selo "Gerada por IA · ainda não revisada" aparece numa questão `ai_unreviewed` (RF-43, CT-26).

  > Como comprovar: ver `✓` em `always shows source and year` e `flags an ai_unreviewed question`, e os selos no topo do print `questao-escada-360.png`.

- [ ] Uma questão sem dicas mostra só a resolução, sem a escada (RF-44, CB-13, CT-26).

  > Como comprovar: ver `✓` em `shows only the solution when the question has no hints` e o print `questao-sem-dicas-1280.png` sem botões numerados.

- [ ] O erro é registrado no caderno com a questão, a resposta e o motivo, e a abertura da dica 3 é enviada para o registro de "precisou da resolução", mesmo com acerto (RF-45, CB-14).

  > Como comprovar: ver `✓` em `records the mistake with question, answer and reason`, `sends the choice and the number of opened hints` e `tells that the solution goes to the mistake log after hint 3 and a right answer`, e o print `questao-acerto-com-resolucao-360-escuro.png`.

- [ ] A tela tem os estados carregando, erro (com "Tentar de novo") e vazio (questão não encontrada), e a saída com resposta pendente pede confirmação (persona, RF-19, RF-68).

  > Como comprovar: ver `✓` em `shows a skeleton while loading`, `shows the error state with retry when the request fails`, `shows the empty state when the question does not exist` e `reports a pending answer to the focus layout`, e os prints `questao-carregando-360.png` e `questao-erro-servidor-1280-escuro.png`.

- [ ] A questão funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe.

  > Como comprovar: o comando de print termina sem falha (ele confere axe e largura) e os oito prints mostram a tela inteira, sem corte lateral.

- [ ] Typecheck e lint do app sem erro nem warning, e os testes da base e das fórmulas continuam passando.

  > Como comprovar: rodar a Verificação e ver código de saída 0, e o baseline sem linha a menos.
