<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Pacote `@synestia/package-schema` em `packages/package-schema/`, com um JSON Schema (draft 2020-12) por tipo de arquivo do pacote em `schema/v1/`, os tipos TypeScript gerados por `json-schema-to-typescript` e um validador de pasta (`validatePackageDir` e o bin `synestia-validate-package`) que aplica os schemas e as referências entre arquivos. A skill `skills/synestia-content-package/SKILL.md` ensina a IA a gerar pacotes e manda validá-los com esse bin antes de compactar. O pacote de exemplo autoral em `fixtures/sample-package/` serve de entrada para os testes daqui e da TASK-08.

**Decisões:**
- **Um schema por tipo de arquivo**, com `common.schema.json` para `id`, `provenance` e a origem do item, em vez de um schema único do pacote: cada arquivo YAML é validado sozinho e o erro aponta o arquivo certo (RF-11). Os `$id` são URNs (`urn:synestia:package-schema:v1:<tipo>`), sem domínio externo ([project/architecture-08]).
- **Versão `1.0.0`** no `schema_version` do manifesto, com a pasta `v1/` para o major. Uma mudança no schema sobe a versão e atualiza a skill na mesma tarefa ([project/development-methodology-03]).
- **Origem por item com herança do manifesto:** `provenance` é obrigatório em todo item; `source` e `license` herdam do manifesto quando ausentes; nas questões, `source` e `year` são obrigatórios, porque a questão mostra sempre os dois (RF-13, RF-43, [project/database-06]).
- **Questões com exatamente 5 alternativas e, se houver dicas, exatamente 3**, como no contrato `options[5]` e `hints[3]?` da spec. Questão sem dicas é válida (RF-44).
- **Números com vírgula** em `column_arithmetic` (`"2,5"`), o formato que o motor da TASK-03 recebe; ponto é recusado para não haver duas grafias.
- **Referências entre arquivos no validador TypeScript** (tópico, questão do simulado, área com peso, mídia existente, nome do arquivo igual ao `id`, assinatura WebP/AVIF), porque JSON Schema não cruza arquivos. A TASK-08 repete essas conferências no servidor, que é quem decide a importação ([project/content-package-03]).
- **Dependências novas** ([project/stack-11]): `ajv` e `ajv-formats` (validador JSON Schema 2020-12 mais usado no Node), `yaml` (parser YAML 1.2 sem dependências), `json-schema-to-typescript` (gera os tipos sem escrevê-los à mão, como pede o RF-14) e `@types/node`. Descartados: `zod` como fonte do schema (não gera um JSON Schema que o servidor Rust consome sem conversão) e `typebox` (o schema deixaria de ser um arquivo JSON publicado).
- **Lint próprio do pacote** (`eslint.config.js` com `strictTypeChecked`, como a Vega), porque os scripts da raiz usam `pnpm -r --if-present` e um pacote sem `lint` passaria em branco na CI ([project/code-style-01]).

**Riscos.** O schema pode precisar mudar durante a fase 1 quando o conteúdo real for escrito; a versão no manifesto e a skill atualizada junto mitigam. O validador TypeScript e o do servidor (TASK-08, com o crate `jsonschema` lendo os mesmos arquivos de `schema/v1/`) podem divergir nas referências entre arquivos; o pacote de exemplo e os mesmos casos de recusa nos dois lados reduzem isso. A evidência da skill é manual, porque depende de uma sessão de IA.

**Referências da spec.** "Contratos e interfaces" (bloco "Pacote de conteúdo" e `provenance`), "Componentes afetados" (`packages/package-schema/`, `skills/synestia-content-package/SKILL.md`, `fixtures/sample-package/`), RF-13, RF-14, RF-15, RF-43, RF-44, CT-11, CA-05, decisões 9 e 10 do registro.

**Arquivos em comum com a onda.** `pnpm-lock.yaml` (gerado pelo `pnpm install` da TASK-01, fora do "Mudar" por não ser declarado por ela), alterado também pela TASK-05 ao instalar o app web: o Coordenador executa as duas em sequência ou roda `pnpm install` de novo na segunda. A TASK-04 não toca em nada daqui.

**O que mudou na execução.**
- **`$id` relativos** (`manifest.schema.json`, `question.schema.json`) em vez de URNs `urn:synestia:package-schema:v1:<tipo>`: o `json-schema-to-typescript` e o Ajv precisam resolver os `$ref` entre os arquivos de `schema/v1/`, e com URN eles não acham o arquivo. A versão continua na pasta `v1/` e no `schema_version` do manifesto, e nenhum domínio externo entrou ([project/architecture-08]).
- **Dois arquivos fora de "Mudar":** `src/schemas.ts` (carrega e registra os oito schemas no Ajv num lugar só) e `src/validate/types.ts` (tipos do resultado da validação, separados para manter os módulos abaixo de 200 linhas, [project/code-style-10]).
- **Tipos gerados como `type`**, não `interface` (ex.: `export type Lesson = Origin & {...}`), porque o schema compõe com `allOf` a origem comum; o uso pelo TypeScript é o mesmo.
- **Evidência da skill:** numa sessão nova, sem o histórico da execução, a skill gerou `/tmp/pacote-fracoes` (1 tema, 1 tópico, 1 lição, 2 questões e 2 cartões), aceito pelo `synestia-validate-package` sem nenhuma correção (RF-15, CT-11).

**Pontos de atenção.**
- A TASK-08 lê os mesmos arquivos de `schema/v1/` no servidor; com os `$id` relativos, o crate `jsonschema` precisa registrar os schemas pelo nome do arquivo para resolver os `$ref`.
- O ajuste de spec pendente sobre `max_decimal_places` no bloco `column_arithmetic`, se aprovado, muda o schema: sobe o `schema_version` e atualiza a skill na mesma tarefa ([project/development-methodology-03]).
