# TASK-04: Base do servidor

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** approved
- **Onda:** 2
- **Dependências:** TASK-01

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Base do servidor
- **Tipo:** tarefa
- **Descrição:** Crate `synestia-server` com `serve`, router, cabeçalhos de segurança, CSRF, problem+json, entrega do frontend, `/healthz`, primeira migração e Docker.
- **Critérios de aceite:**
  - [ ] O crate `synestia-server` compila sem warnings e os comandos `serve`, `openapi`, `backup` e `restore` existem, com `backup` e `restore` reservados para a TASK-14.
  - [ ] Toda resposta, em `/` e em `/api/v1`, tem CSP sem inline, `frame-ancestors 'none'`, `Referrer-Policy` e `nosniff`, e o HSTS só sai com TLS.
  - [ ] Toda alteração sem a origem do próprio app é recusada com `csrf_rejected`, e a leitura passa.
  - [ ] Os erros saem em `application/problem+json` com `code` estável, e nenhuma rota da API cai no frontend.
  - [ ] O relógio e a geração de ids são injetáveis, e o apoio de testes sobe um PostgreSQL real com as migrações.
  - [ ] A imagem Docker roda sem root, o `docker-compose.yml` sobe o app com o PostgreSQL e o `/healthz` responde.
  - [ ] O `.env.example` documenta todas as variáveis `SYNESTIA_`, e a CI audita as dependências Rust e mede a cobertura das camadas de domínio.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-01
