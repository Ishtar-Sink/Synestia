### Concluída quando

- [x] O pacote de exemplo é importado só depois de validado por inteiro contra o schema, e o relatório traz as etapas e as contagens de temas, tópicos, lições, questões, cartões, propostas e simulados (RF-10, RF-12, CT-09).

  > Como comprovar: abrir `content-import.txt` e ver `valid_package_is_imported_with_report` com `ok`; o teste compara as contagens com os arquivos de `fixtures/sample-package/`.

- [x] Um pacote com qualquer item inválido é recusado inteiro, sem gravar nada, com a lista de erros, cada um com o caminho do item e o motivo, mesmo quando é um só entre muitos (RF-11, CT-10, CB-03).

  > Como comprovar: em `content-import.txt`, ver `package_without_answer_is_rejected_and_nothing_is_stored` e `single_invalid_item_among_many_rejects_whole_package` com `ok`.

- [x] Uma mídia com extensão falsa, como um executável chamado `.png`, recusa o pacote e aparece na lista de erros (CB-04).

  > Como comprovar: em `content-import.txt`, ver `fake_png_media_is_rejected` com `ok`; em `content-unit.txt`, ver `rejects_executable_disguised_as_png` com `ok`.

- [x] Importar de novo a mesma versão de um pacote é recusado como duplicado, sem gravar nada (CB-05).

  > Como comprovar: em `content-import.txt`, ver `reimporting_same_version_is_rejected_as_duplicate` com `ok`.

- [x] Cada item importado guarda a fonte, o ano, a licença e a procedência, e a questão de IA não revisada sai marcada (RF-13, CT-09).

  > Como comprovar: abrir `content-catalog.txt` e ver `imported_items_keep_source_year_license_and_provenance` e `question_endpoint_hides_answer_and_flags_ai_unreviewed` com `ok`.

- [x] A importação e o catálogo exigem a sessão autenticada, e o `.zip` com caminho perigoso é recusado.

  > Como comprovar: em `content-import.txt`, ver `import_requires_authentication` e `path_traversal_entry_is_rejected` com `ok`.

- [x] O código passa em `cargo fmt` e em `cargo clippy -- -D warnings`, sem `unwrap` nem `expect` fora dos testes e sem arquivo acima de 200 linhas.

  > Como comprovar: rodar a Verificação e ver os dois primeiros comandos sem saída de erro; rodar `wc -l apps/server/src/content/*/*.rs` e ver todos abaixo de 200.
