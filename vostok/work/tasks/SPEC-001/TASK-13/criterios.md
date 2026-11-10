### Concluída quando

- [ ] O rascunho de redação de cada proposta é salvo no servidor e volta igual depois de recarregar a página (RF-63).

  > Como comprovar: abrir `redacao-rascunho.txt` e ver aprovado `saves_and_reloads_the_draft`.

- [ ] Cada salvamento substitui o anterior, e a proposta tem um único rascunho por conta (RF-63).

  > Como comprovar: em `redacao-rascunho.txt`, ver aprovado `each_save_replaces_the_previous_draft`.

- [ ] Sem rascunho, a leitura devolve um texto vazio; proposta inexistente e rascunho inválido são recusados com códigos estáveis (RF-63).

  > Como comprovar: em `redacao-rascunho.txt`, ver aprovados `get_without_a_draft_returns_an_empty_text`, `rejects_an_invalid_draft` e `unknown_prompt_returns_not_found`; em `redacao-dominio.txt`, os 4 testes aprovados.

- [ ] A rota do rascunho está no OpenAPI, e o código passa no `clippy` e no `fmt` sem avisos.

  > Como comprovar: abrir `redacao-rotas.txt` e ver `/api/v1/essays/{id}/draft`; rodar a Verificação e ver `clippy` e `fmt` sem nenhuma mensagem.
