### Concluída quando

- [ ] O caderno agrupa as entradas abertas por motivo, na ordem fixa, e dentro de cada motivo por tópico, com quando cada uma volta (RF-47, CT-27).

  > Como comprovar: ver `✓` em `groups open entries by reason in the fixed order`, `groups each reason by topic and sorts by return day` e `groups two mistakes by reason as in CT-27` em `mistake-log-tests.txt`, e o print `caderno-agrupado-1280.png` com os grupos na ordem e "Volta amanhã" nos cartões.

- [ ] As entradas já superadas aparecem num bloco próprio (RF-47).

  > Como comprovar: ver `✓` em `separates open entries from overcome ones` e `shows the overcome entries collapsed`, e o print `caderno-superados-360.png` com "Já superados (3)".

- [ ] "Refazer agora" abre a questão em modo foco começando pela dica ligada ao motivo registrado (RF-48, CT-27).

  > Como comprovar: ver `✓` em `links Refazer agora to the question starting at the hint of the reason` e `starts Refazer agora at hint 2 for which operation`, e o print `caderno-refazer-dica-2-360.png` com só o botão "2 · Qual conta resolve".

- [ ] A tela tem os estados vazio (com a explicação da volta em 1, 3 e 7 dias), carregando e erro (com "Tentar de novo"), e nunca usa o tom de perigo no erro de estudo (persona, RF-68, RN-14).

  > Como comprovar: ver `✓` em `shows the empty state with an explanation`, `shows a skeleton while loading`, `shows the error state with retry when the request fails` e `never uses the danger tone`, e os prints `caderno-vazio-360.png`, `caderno-carregando-1280-escuro.png` e `caderno-erro-servidor-1280.png`.

- [ ] O caderno é aberto pela navegação: a área Revisar tem as abas "Cartões do dia" e "Caderno de erros", como no protótipo, a aba atual fica marcada e o destino "Revisar" continua atual no caderno (RF-47).

  > Como comprovar: abrir `review-tabs-e2e.txt` e ver `navegacao-revisar-caderno` passando; ver `✓` em `marks only the current tab with aria-current` e `shows the review tabs with Caderno de erros as current`; e abrir o print `revisar-abas-360-claro.png` com as duas abas e "Cartões do dia" marcada.

- [ ] A revisão de cartões continua funcionando depois de a consulta dos cartões devidos ser compartilhada com a aba "Cartões do dia" (RF-47).

  > Como comprovar: em `review-tabs-tests.txt`, ver os testes da `ReviewSession` com `✓`, e o baseline sem linha a menos.

- [ ] O caderno funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violações do axe.

  > Como comprovar: o comando de print termina sem falha (ele confere axe e largura) e os prints `caderno-agrupado-1280.png` e `caderno-agrupado-360-escuro.png` mostram a tela inteira, sem corte lateral.

- [ ] Typecheck e lint do app sem erro nem warning, e os testes da base e da questão continuam passando.

  > Como comprovar: rodar a Verificação e ver código de saída 0, e o baseline sem linha a menos.
