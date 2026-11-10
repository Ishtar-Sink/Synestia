### Concluída quando

- [ ] O workspace pnpm instala e os scripts da raiz rodam sem erro.

  > Como comprovar: abrir `workspace-pnpm.txt` e ver o `pnpm install` e os comandos `-r` terminando sem `ERR_PNPM`.

- [ ] O workspace Cargo declara `apps/server` como membro, com edição 2024 e `unsafe_code` proibido.

  > Como comprovar: abrir `Cargo.toml` e ver `members = ["apps/server"]`, `edition = "2024"` e `unsafe_code = "forbid"`.

- [ ] A CI tem os jobs de Rust e web, com lint, testes e auditoria, e passa no GitHub.

  > Como comprovar: abrir `ci-yaml.txt` e ver `['rust', 'web']`, e o print `ci-run.png` com os dois jobs verdes.

- [ ] O glossário pt-br ↔ en tem os termos do domínio.

  > Como comprovar: abrir `docs/glossario.md` e ver a tabela com Lição ↔ `Lesson`, Cartão ↔ `Card`, Simulado ↔ `MockExam` e Caderno de erros ↔ `MistakeLog`.
