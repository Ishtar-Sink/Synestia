### Concluída quando

- [ ] A importação mostra o progresso por etapa: o envio do arquivo com a porcentagem e, depois, a validação e a gravação com a barra em movimento (RF-12).

  > Como comprovar: em `content-import-unit.txt`, `reports upload progress in bytes` e `shows the processing stage as indeterminate after the upload` passam; o print `importar-progresso-360-escuro.png` mostra "Etapa 2 de 2".

- [ ] No fim, o resumo mostra temas, tópicos, lições, questões, cartões, propostas e simulados do pacote importado (RF-12).

  > Como comprovar: em `content-import-e2e.txt`, `imports a valid package and shows the summary` passa; o print `importar-resumo-1280-claro.png` mostra as sete contagens.

- [ ] Um pacote com qualquer item inválido aparece como recusado, com "Nada foi importado." e a lista de erros, cada um com o caminho do item e o motivo traduzido (RF-11).

  > Como comprovar: em `content-import-unit.txt`, `lists each invalid item with its path and reason` passa; os prints `importar-erros-1280-escuro.png` e `importar-erros-360-claro.png` mostram os três itens.

- [ ] O pacote duplicado e a falha do servidor têm mensagem própria, e nenhum erro de pacote usa o tom `danger`.

  > Como comprovar: em `content-import-unit.txt`, `shows the duplicate package message` e `never uses the danger tone for a rejected package` passam; os prints `importar-duplicado-360-escuro.png` e `importar-falha-1280-claro.png` mostram as duas mensagens.

- [ ] A tela tem os estados vazio (com explicação), carregando (etapas) e erro, a 360 e a 1280 px, nos dois temas e sem violação de axe.

  > Como comprovar: os 7 prints foram gravados (o spec falha com violação de axe), e `has no axe violations in each state` passa em `content-import-unit.txt`.
