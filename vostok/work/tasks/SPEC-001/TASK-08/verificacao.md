### Baseline

- `cargo test -p synestia-server 2>&1 | grep '^test ' | grep -v 'content' | sort`
- `cargo clippy -p synestia-server --all-targets -- -D warnings 2>&1 | grep -cE '^(warning|error)'`
- `git ls-files -- packages/package-schema fixtures/sample-package | sort`
- `cargo run -q -p synestia-server -- openapi | python3 -c "import json,sys; print('\n'.join(sorted(json.load(sys.stdin)['paths'])))"` (muda): a tarefa acrescenta `/api/v1/content-packages`, `/api/v1/lessons/{id}`, `/api/v1/questions/{id}` e `/api/v1/media/{id}`

### Verificação

```bash
cargo test -p synestia-server --test openapi_refs
cargo fmt --all -- --check
cargo clippy -p synestia-server --all-targets -- -D warnings
# evidência: content-unit.txt
cargo test -p synestia-server --lib content::
# evidência: content-import.txt
cargo test -p synestia-server --test content_import
# evidência: content-catalog.txt
cargo test -p synestia-server --test content_catalog
```

### Evidências

- `content-unit.txt` (automática, da verificação)
  - Título: Regras de procedência, referências e mídia
  - Prova: as regras puras da importação passam: as quatro procedências e o selo de IA (RF-13, RN-15), a conferência das referências entre itens (RF-11), o relatório com etapas e contagens (RF-12), o caminho perigoso no `.zip` e a mídia disfarçada (CB-04).
  - Trecho: `test content::domain::references::tests::accepts_consistent_package ... ok`, `test content::infrastructure::media_inspector::tests::rejects_executable_disguised_as_png ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
- `content-import.txt` (automática, da verificação)
  - Título: Pacote válido entra, inválido não grava nada
  - Prova: contra um PostgreSQL real, o pacote de exemplo é importado com o relatório (CT-09, RF-10, RF-12), um item sem gabarito recusa o pacote inteiro com o caminho e o motivo (CT-10, RF-11, CB-03), a mídia de extensão falsa é citada (CB-04) e a reimportação da mesma versão é recusada (CB-05), sem gravar nada nos casos recusados.
  - Trecho: `test valid_package_is_imported_with_report ... ok`, `test package_without_answer_is_rejected_and_nothing_is_stored ... ok`, `test fake_png_media_is_rejected ... ok`, `test reimporting_same_version_is_rejected_as_duplicate ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
- `content-catalog.txt` (automática, da verificação)
  - Título: Fonte, ano, licença e procedência por item
  - Prova: cada item importado guarda fonte, ano, licença e procedência (CT-09, RF-13), a questão não expõe o gabarito e marca o conteúdo de IA não revisado (RN-15), e a mídia é servida com `nosniff` (RNF-10).
  - Trecho: `test imported_items_keep_source_year_license_and_provenance ... ok`, `test question_endpoint_hides_answer_and_flags_ai_unreviewed ... ok` e `test result: ok`.
  - Falha: `FAILED`, `panicked` ou `test result: FAILED`.
