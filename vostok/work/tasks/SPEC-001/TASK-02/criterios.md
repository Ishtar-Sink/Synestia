### Concluída quando

- [x] O schema versionado do pacote está publicado em `packages/package-schema`, com um arquivo por tipo de item e os tipos TypeScript gerados (RF-14).

  > Como comprovar: abrir `packages/package-schema/schema/v1/` e ver os oito `.schema.json`, e `src/generated/` com os tipos `Manifest`, `Lesson` e `Question`; o `typecheck` da Verificação termina sem erro.

- [x] O schema e o validador aceitam o pacote de exemplo e recusam cada item inválido com o caminho e o motivo (RF-14, CT-11).

  > Como comprovar: abrir `schema-tests.txt` e ver os 16 testes com `✓`, e `sample-package-valid.txt` com `pacote válido: fixtures/sample-package`.

- [x] O pacote de exemplo é autoral e tem os 8 tipos de bloco, uma questão com as três dicas e uma `ai_unreviewed` sem dicas.

  > Como comprovar: abrir `fixtures/sample-package/lessons/divisao-na-chave.yaml` e ver um bloco de cada tipo; em `questions/`, ver `divisao-001.yaml` com três `hints` e `divisao-002.yaml` com `provenance: ai_unreviewed` e sem `hints`.

- [x] A skill de IA descreve o schema e um pacote gerado por ela passa na validação (RF-15, CT-11).

  > Como comprovar: abrir `skills/synestia-content-package/SKILL.md` e ver as seções "Campos por arquivo", "Regras" e "Passos"; abrir `skill-pacote-gerado.txt` e ver `pacote válido`.
