# TASK-01: Monorepo e CI

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 1
- **Dependências:** -

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Monorepo e CI
- **Tipo:** tarefa
- **Descrição:** Workspaces Cargo e pnpm, CI com lint, typecheck, testes, cobertura e auditoria, e o glossário pt-br e en.
- **Critérios de aceite:**
  - [ ] O workspace pnpm instala e os scripts da raiz rodam sem erro.
  - [ ] O workspace Cargo declara `apps/server` como membro, com edição 2024 e `unsafe_code` proibido.
  - [ ] A CI tem os jobs de Rust e web, com lint, testes e auditoria, e passa no GitHub.
  - [ ] O glossário pt-br ↔ en tem os termos do domínio.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** -
