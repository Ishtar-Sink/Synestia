### Concluída quando

- [ ] O tamanho do texto de estudo tem três níveis, muda só o conteúdo de estudo e fica salvo (RF-64, CT-35).

  > Como comprovar: abrir o print `configuracoes-texto-grande-360-claro.png` e ver a prévia maior com "A+"; em `settings-tests.txt`, ver `✓ changes the study text size and keeps it` e `✓ applies and stores the chosen size`.

- [ ] O tema muda e fica salvo no navegador (RF-64, CT-35).

  > Como comprovar: abrir `settings-tests.txt` e ver `✓ saves the theme in the browser`; comparar `configuracoes-360-claro.png` e `configuracoes-1280-escuro.png`.

- [ ] O novo tempo de bloqueio por inatividade é gravado no servidor e passa a valer (RF-64, CT-35).

  > Como comprovar: abrir `settings-tests.txt` e ver `✓ saves the new lock time on the server` e `✓ offers only the lock times the server accepts`.

- [ ] As sessões abertas aparecem, com a atual marcada, e as outras podem ser encerradas (RF-05).

  > Como comprovar: abrir `settings-tests.txt` e ver `✓ lists the open sessions and marks this one` e `✓ ends another session`; no print `configuracoes-360-claro.png`, ver "Esta sessão" e "Encerrar".

- [ ] O usuário exporta os próprios dados em JSON e em CSV (RF-07).

  > Como comprovar: abrir `settings-tests.txt` e ver `✓ links the JSON and CSV exports`; no print `configuracoes-360-claro.png`, ver os dois botões.

- [ ] O usuário exclui a própria conta depois de confirmar com senha e código, e o erro de senha ou código é explicado (RF-08).

  > Como comprovar: abrir o print `configuracoes-excluir-conta-360-escuro.png` e ver os dois campos; em `settings-tests.txt`, ver `✓ deletes the account and leaves the app` e `✓ explains a wrong password or code`.

- [ ] A administração leva à importação de pacote e vê o aviso de backup velho, ou de nenhum backup (RF-65).

  > Como comprovar: abrir os prints `configuracoes-360-claro.png` ("O último backup tem 9 dias") e `configuracoes-sem-backup-1280-claro.png` ("Nenhum backup feito ainda"); em `settings-tests.txt`, ver `✓ links to the package import` e `✓ warns about a stale backup`.

- [ ] A tela tem os estados vazio (nenhum backup), carregando e erro, e funciona a 360 px e a 1280 px, nos temas claro e escuro, sem rolagem horizontal e sem violação do axe (RF-64, RF-65).

  > Como comprovar: abrir os prints `configuracoes-sem-backup-1280-claro.png`, `configuracoes-carregando-360-claro.png` e `configuracoes-erro-1280-claro.png` e ver o texto explicativo, o skeleton e "Tentar de novo"; ver no log do Playwright os sete testes passando, sem violação.
