### Baseline

- `cargo test -p synestia-server --lib 2>&1 | grep '^test ' | grep -v '^test result' | sort`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print(chr(10).join(sorted(json.load(sys.stdin)['paths'])))"`
- `cargo clippy -p synestia-server --all-targets -- -D warnings 2>&1 | grep -E '^(warning|error)' | sort`

### Verificação

```bash
# evidência: redacao-dominio.txt
cargo test -p synestia-server --lib essays::
# evidência: redacao-rascunho.txt
cargo test -p synestia-server --test essays_drafts
# evidência: redacao-rotas.txt
cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print(chr(10).join(p for p in sorted(json.load(sys.stdin)['paths']) if '/essays' in p))"
cargo clippy -p synestia-server --all-targets -- -D warnings
cargo fmt --all -- --check
```

Resultado esperado: `test result: ok` nos dois `cargo test`, com os 4 testes de domínio e os 6 de integração dos passos 2 e 4; a rota `/api/v1/essays/{id}/draft` no OpenAPI; `clippy` e `fmt` sem mensagens.

### Evidências

- `redacao-dominio.txt` (automática, da verificação)
  - Título: Validação do rascunho de redação
  - Prova: o rascunho aceita de 10 a 12 palavras por linha e até 20.000 caracteres, e o rascunho vazio usa 11 palavras por linha (RF-63).
  - Trecho: `test essays::domain::draft::tests::rejects_words_per_line_outside_the_range ... ok` e `test result: ok. 4 passed`.
  - Falha: `FAILED` num teste de `essays::domain::draft`.
  - Requer: `apps/server/src/essays/domain/draft.rs`
- `redacao-rascunho.txt` (automática, da verificação)
  - Título: Rascunho salvo no servidor e lido de volta
  - Prova: cada salvamento grava o rascunho da proposta no servidor, substituindo o anterior, e a leitura depois de recarregar devolve o texto salvo (RF-63).
  - Trecho: `test saves_and_reloads_the_draft ... ok`, `test each_save_replaces_the_previous_draft ... ok` e `test result: ok. 6 passed`.
  - Falha: `FAILED` com o texto lido diferente do salvo, ou mais de uma linha em `essay_drafts`.
  - Requer: `apps/server/tests/essays_drafts.rs`, `apps/server/src/essays/interface/routes.rs`
- `redacao-rotas.txt` (automática, da verificação)
  - Título: Rota do rascunho publicada no OpenAPI
  - Prova: o contrato da spec para o rascunho está no OpenAPI gerado, base dos tipos da TASK-24 ([project/api-02]).
  - Trecho: a linha `/api/v1/essays/{id}/draft`.
  - Falha: saída vazia.
  - Requer: `apps/server/src/essays/interface/routes.rs`
