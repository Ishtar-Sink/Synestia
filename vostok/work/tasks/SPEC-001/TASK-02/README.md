# TASK-02: Schema do pacote e skill de IA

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

- **Título:** Schema do pacote e skill de IA
- **Tipo:** tarefa
- **Descrição:** Schema JSON versionado do pacote, os tipos gerados, a skill que gera pacotes válidos e o pacote de exemplo autoral.
- **Critérios de aceite:**
  - [ ] O schema versionado do pacote está publicado em `packages/package-schema`, com um arquivo por tipo de item e os tipos TypeScript gerados (RF-14).
  - [ ] O schema e o validador aceitam o pacote de exemplo e recusam cada item inválido com o caminho e o motivo (RF-14, CT-11).
  - [ ] O pacote de exemplo é autoral e tem os 8 tipos de bloco, uma questão com as três dicas e uma `ai_unreviewed` sem dicas.
  - [ ] A skill de IA descreve o schema e um pacote gerado por ela passa na validação (RF-15, CT-11).
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-01
