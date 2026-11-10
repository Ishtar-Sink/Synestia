# Metodologia de desenvolvimento

Define como o trabalho é conduzido, versionado e integrado no Synestia.

[project/development-methodology-01]: TDD: o teste que falha é escrito antes do código que o faz passar, em toda regra de negócio, endpoint e correção de bug.
[project/development-methodology-02]: Mudança de esquema do banco só por migração versionada; uma migração já aplicada nunca é editada.
[project/development-methodology-03]: Mudança no schema do pacote de conteúdo sobe a versão dele e atualiza, na mesma tarefa, o schema publicado e a skill de IA que o descreve.
[project/development-methodology-04]: Mudança no contrato da API atualiza o OpenAPI na mesma tarefa.
[project/development-methodology-05]: Uma decisão que vale para o ecossistema inteiro é levada para `Ishtar-Sink/.github`, e um componente compartilhado para `Ishtar-Sink/Vega`; nada disso fica só no Synestia.
[project/development-methodology-06]: Commits no padrão Conventional Commits (`feat:`, `fix:`, ...), com a descrição em `pt-br`.
[project/development-methodology-07]: A CI roda lint, typecheck, testes e auditoria de dependências; uma falha em qualquer um impede a integração.
[project/development-methodology-08]: Recurso da fase 2 ou da fase 3 do ESTUDO-001 só entra antes da hora com uma decisão registrada na memória.
