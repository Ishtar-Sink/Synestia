### Ler

- `vostok/work/specs/refined/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` (seção "Contratos e interfaces", bloco "Pacote de conteúdo", e RF-13, RF-14, RF-15, RF-43, CT-11)
- `vostok/rules/project/content-package.md`
- `vostok/rules/project/database.md` (database-06, procedência por item)
- `vostok/rules/project/development-methodology.md` (development-methodology-03)
- `vostok/rules/project/code-style.md`
- `vostok/rules/project/pedagogy.md`
- `vostok/rules/project/language.md`
- `package.json`
- `pnpm-workspace.yaml`
- `../vega/eslint.config.js` (base do lint TypeScript)
- `../vega/package.json` (versões de `typescript`, `eslint`, `typescript-eslint`, `prettier` e `vitest`)

### Mudar

- `packages/package-schema/package.json` (criar): pacote `@synestia/package-schema`, com o bin do validador e os scripts `build`, `typecheck`, `lint`, `format:check`, `test` e `gen:types`.
- `packages/package-schema/tsconfig.json` (criar): TypeScript `strict` para o código e os testes, sem emitir.
- `packages/package-schema/tsconfig.build.json` (criar): build de `src/` para `dist/`.
- `packages/package-schema/eslint.config.js` (criar): `typescript-eslint` `strictTypeChecked`, como na Vega, sem os plugins de React.
- `packages/package-schema/schema/v1/common.schema.json` (criar): definições comuns (`id`, `markdown`, `provenance`, origem do item).
- `packages/package-schema/schema/v1/manifest.schema.json` (criar): `manifest.json`.
- `packages/package-schema/schema/v1/theme.schema.json` (criar): `themes/<tema>.yaml`, tema e tópicos.
- `packages/package-schema/schema/v1/lesson.schema.json` (criar): `lessons/<id>.yaml`, com os 8 tipos de bloco.
- `packages/package-schema/schema/v1/question.schema.json` (criar): `questions/<id>.yaml`.
- `packages/package-schema/schema/v1/card.schema.json` (criar): `cards/<id>.yaml`.
- `packages/package-schema/schema/v1/essay.schema.json` (criar): `essays/<id>.yaml`.
- `packages/package-schema/schema/v1/mock-exam.schema.json` (criar): `mock-exams/<id>.yaml`.
- `packages/package-schema/src/generated/` (criar): tipos TypeScript gerados dos schemas pelo `gen:types` (RF-14).
- `packages/package-schema/src/index.ts` (criar): exporta `SCHEMA_VERSION`, os schemas, os tipos e `validatePackageDir`.
- `packages/package-schema/src/validate/load-package.ts` (criar): lê a pasta do pacote e classifica cada arquivo pelo tipo.
- `packages/package-schema/src/validate/validate-package.ts` (criar): valida cada arquivo contra o schema e devolve as contagens e os problemas com caminho e motivo.
- `packages/package-schema/src/validate/check-references.ts` (criar): confere referências entre arquivos (tópico, questão, área, mídia, nome do arquivo igual ao `id`).
- `packages/package-schema/src/cli.ts` (criar): `synestia-validate-package <pasta>`, com código de saída 0 ou 1.
- `packages/package-schema/tests/schema.test.ts` (criar): testes de aceite e recusa de cada schema.
- `packages/package-schema/tests/validate-package.test.ts` (criar): testes do validador da pasta e das referências.
- `packages/package-schema/tests/cli.test.ts` (criar): testes da saída e do código de saída do CLI.
- `skills/synestia-content-package/SKILL.md` (criar): skill de IA que descreve o schema e gera pacotes válidos (RF-15).
- `fixtures/sample-package/manifest.json` (criar): manifesto do pacote de exemplo autoral.
- `fixtures/sample-package/themes/matematica-basica.yaml` (criar): tema com os tópicos `divisao` e `multiplicacao`.
- `fixtures/sample-package/lessons/divisao-na-chave.yaml` (criar): lição com os 8 tipos de bloco.
- `fixtures/sample-package/questions/divisao-001.yaml` (criar): questão autoral com as três dicas e a resolução.
- `fixtures/sample-package/questions/divisao-002.yaml` (criar): questão `ai_unreviewed` sem dicas.
- `fixtures/sample-package/cards/divisao-001.yaml` (criar): cartão.
- `fixtures/sample-package/cards/divisao-002.yaml` (criar): cartão.
- `fixtures/sample-package/cards/multiplicacao-001.yaml` (criar): cartão.
- `fixtures/sample-package/essays/proposta-001.yaml` (criar): proposta de redação autoral.
- `fixtures/sample-package/mock-exams/simulado-curto.yaml` (criar): simulado com duas questões e pesos por área.
- `fixtures/sample-package/media/tabuada-do-2.webp` (criar): imagem WebP de 1×1 usada pelo bloco `media`.

### Passos

1. `packages/package-schema/package.json` (criar): `{"name": "@synestia/package-schema", "version": "1.0.0", "private": true, "type": "module", "license": "AGPL-3.0-only", "exports": {".": "./dist/index.js", "./schema/v1/*": "./schema/v1/*"}, "bin": {"synestia-validate-package": "./dist/cli.js"}, "files": ["dist", "schema"], "scripts": {"build": "tsc -p tsconfig.build.json", "typecheck": "tsc --noEmit", "lint": "eslint .", "format:check": "prettier --check .", "test": "vitest run", "gen:types": "json2ts --cwd schema/v1 -i 'schema/v1/*.schema.json' -o src/generated/ --no-additionalProperties"}}`, com `dependencies` `ajv` (^8), `ajv-formats` (^3) e `yaml` (^2), e `devDependencies` `typescript`, `eslint`, `typescript-eslint`, `prettier` e `vitest` nas versões de `../vega/package.json`, mais `json-schema-to-typescript` (^15) e `@types/node` (^22). Acrescente `"prettier": {"singleQuote": true, "printWidth": 100}`. Confira: `pnpm install` na raiz termina com código 0 e o `pnpm-lock.yaml` (gerado pelo `pnpm install` da TASK-01) passa a citar `packages/package-schema`.
2. `packages/package-schema/tsconfig.json` (criar): `compilerOptions` com `target` e `lib` `ES2023`, `module` e `moduleResolution` `NodeNext`, `strict: true`, `noUncheckedIndexedAccess: true`, `exactOptionalPropertyTypes: true`, `resolveJsonModule: true`, `noEmit: true`, `types: ["node"]`; `include: ["src", "tests"]`. `packages/package-schema/tsconfig.build.json` (criar): `extends: "./tsconfig.json"`, `compilerOptions` com `noEmit: false`, `outDir: "dist"`, `rootDir: "src"`, `declaration: true`; `include: ["src"]`. Confira: `pnpm --filter @synestia/package-schema typecheck` só reclama de arquivos que ainda faltam.
3. `packages/package-schema/eslint.config.js` (criar): `tseslint.config({ ignores: ['dist', 'src/generated'] }, ...tseslint.configs.strictTypeChecked, { languageOptions: { parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname } } }, { files: ['eslint.config.js'], ...tseslint.configs.disableTypeChecked })`. Confira: `pnpm --filter @synestia/package-schema lint` roda sem erro de configuração.
4. `packages/package-schema/schema/v1/common.schema.json` (criar): JSON Schema draft 2020-12, `$id: "urn:synestia:package-schema:v1:common"`, com `$defs`: `id` (string, `pattern: "^[a-z0-9][a-z0-9-]{0,63}$"`), `markdown` (string, `minLength: 1`, `maxLength: 20000`), `provenance` (`enum: ["authored", "imported", "ai_reviewed", "ai_unreviewed"]`), `license` (string, `minLength: 1`, `maxLength: 100`), `year` (integer, 1900 a 2100) e `origin` (objeto com `provenance` obrigatório e `source`, `year`, `license` opcionais; `source` e `license` herdam do manifesto quando ausentes). Todo schema dos passos 4 a 9 tem `title` igual ao nome da interface gerada: `Common`, `Manifest`, `Theme`, `Lesson`, `Question`, `Card`, `Essay` e `MockExam`. Confira: `python3 -c "import json; json.load(open('packages/package-schema/schema/v1/common.schema.json'))"` termina com código 0.
5. `packages/package-schema/schema/v1/manifest.schema.json` (criar): `$id: "urn:synestia:package-schema:v1:manifest"`, objeto com `additionalProperties: false` e todos obrigatórios: `schema_version` (`const: "1.0.0"`), `package_id` (`$ref` `common#/$defs/id`), `version` (semver, `pattern: "^\\d+\\.\\d+\\.\\d+$"`), `title` (1 a 200), `license` e `source` (1 a 300). Confira: o JSON carrega como no passo 4.
6. `packages/package-schema/schema/v1/theme.schema.json` (criar): `$id` `...:v1:theme`, objeto `{ id, title, order (integer ≥ 0), topics: [{ id, title, summary? (markdown), order }] }` com `topics` `minItems: 1` e `additionalProperties: false` em tudo. Confira: o JSON carrega.
7. `packages/package-schema/schema/v1/lesson.schema.json` (criar): `$id` `...:v1:lesson`, objeto `{ id, topic (id), title, order, blocks (minItems 1) }` mais as propriedades de `origin` (`allOf` com `common#/$defs/origin`) e `unevaluatedProperties: false`. Cada bloco é um `oneOf` discriminado por `type`, com `additionalProperties: false`:
   - `step`: `title?`, `body` (markdown);
   - `check`: `prompt`, `options` (2 a 5 itens `{ id: "A".."E", text }`), `answer` (`A`..`E`), `why` (markdown, a explicação do erro, RF-31);
   - `everyday`: `body`;
   - `column_arithmetic`: `operation` (`divide | multiply | add | subtract`), `left` e `right` (string, `pattern: "^\\d{1,9}(,\\d{1,6})?$"`, vírgula como separador decimal);
   - `formula`: `latex` (1 a 2000), `caption?`;
   - `pitfall`: `body`;
   - `media`: `oneOf` entre `{ kind: "image", src (pattern `^media/[a-z0-9-]+\\.(webp|avif)$`), alt (1 a 300) }` e `{ kind: "table", caption, header (1 a 8 strings), rows (1 a 50 linhas de strings) }`;
   - `your_turn`: `prompt`, `answer`, `explanation?`.
   Confira: o JSON carrega.
8. `packages/package-schema/schema/v1/question.schema.json` (criar): `$id` `...:v1:question`, objeto `{ id, topic, statement (markdown), options (exatamente 5, `minItems` e `maxItems` 5, `{ id: "A".."E", text }`), answer (`A`..`E`), hints? (exatamente 3 markdown, na ordem enunciado, qual conta, a conta), solution_lines (minItems 1, `{ text, why? }`), source, year, provenance, license? }`, com `source` e `year` obrigatórios (RF-43) e `unevaluatedProperties: false`. Confira: o JSON carrega.
9. `packages/package-schema/schema/v1/card.schema.json`, `essay.schema.json` e `mock-exam.schema.json` (criar): `card` `{ id, topic, front, back }` + `origin`; `essay` `{ id, title, prompt (markdown), support_texts (0 a 5 `{ title?, body, source? }`), min_lines (integer ≥ 1), max_lines (integer ≥ 1) }` + `origin`; `mock-exam` `{ id, title, duration_minutes (1 a 600), questions (minItems 1, `{ question (id), area (id) }`), area_weights (objeto `propertyNames` com o pattern de `id` e valores numéricos > 0) }` + `origin`. Confira: os três JSON carregam.
10. `fixtures/sample-package/` (criar): escreva o pacote de exemplo autoral, sem nenhuma questão de prova oficial ([project/content-package-05]):
    - `manifest.json`: `{"schema_version": "1.0.0", "package_id": "synestia-exemplo", "version": "1.0.0", "title": "Pacote de exemplo do Synestia", "license": "CC-BY-4.0", "source": "Synestia (autoral)"}`;
    - `themes/matematica-basica.yaml`: tema `matematica-basica` com os tópicos `divisao` (order 0) e `multiplicacao` (order 1);
    - `lessons/divisao-na-chave.yaml`: tópico `divisao`, `provenance: authored`, e um bloco de cada tipo, na ordem `step`, `check`, `everyday`, `column_arithmetic` (`divide`, `"287"`, `"11"`), `formula` (`\frac{287}{11} = 26 + \frac{1}{11}`), `pitfall`, `media` (`kind: image`, `src: media/tabuada-do-2.webp`) e `your_turn`;
    - `questions/divisao-001.yaml`: tópico `divisao`, 5 alternativas, `answer: C`, as três `hints`, três `solution_lines` com `why`, `source: "Synestia (autoral)"`, `year: 2026`, `provenance: authored`;
    - `questions/divisao-002.yaml`: tópico `divisao`, 5 alternativas, sem `hints`, duas `solution_lines`, `source: "Synestia (autoral)"`, `year: 2026`, `provenance: ai_unreviewed`;
    - `cards/divisao-001.yaml`, `cards/divisao-002.yaml` (tópico `divisao`) e `cards/multiplicacao-001.yaml` (tópico `multiplicacao`), com `provenance: authored`;
    - `essays/proposta-001.yaml`: proposta autoral com um texto de apoio, `min_lines: 18`, `max_lines: 30`;
    - `mock-exams/simulado-curto.yaml`: `duration_minutes: 20`, questões `divisao-001` e `divisao-002` na área `matematica`, `area_weights: {matematica: 1}`;
    - `media/tabuada-do-2.webp`: gere com `python3 -c "import base64,pathlib; pathlib.Path('fixtures/sample-package/media/tabuada-do-2.webp').write_bytes(base64.b64decode('UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA=='))"`.
    Confira: `python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in glob.glob('fixtures/sample-package/**/*.yaml', recursive=True)]"` termina com código 0 e `head -c 12 fixtures/sample-package/media/tabuada-do-2.webp | od -c` mostra `R I F F` e `W E B P`.
11. `packages/package-schema/src/generated/` (criar): rode `pnpm --filter @synestia/package-schema gen:types`. Confira: a pasta tem um `.ts` por schema, com as interfaces `Manifest`, `Theme`, `Lesson`, `Question`, `Card`, `Essay` e `MockExam`.
12. `packages/package-schema/tests/schema.test.ts` (criar): com Vitest e Ajv 2020 (`ajv/dist/2020`) carregando os oito schemas, escreva os testes, que devem falhar por faltar `src/index.ts`: `accepts every file of the sample package`, `rejects a question without answer`, `rejects a question with four options`, `rejects a question with two hints`, `rejects an unknown lesson block type`, `rejects provenance outside the four values`, `rejects a manifest with another schema_version` e `rejects column arithmetic with a dot as decimal separator`. Cada teste de recusa parte de uma cópia do item do pacote de exemplo com uma única mudança. Confira: `pnpm --filter @synestia/package-schema exec vitest run tests/schema.test.ts` falha por import ausente.
13. `packages/package-schema/tests/validate-package.test.ts` e `packages/package-schema/tests/cli.test.ts` (criar): copie `fixtures/sample-package` para uma pasta de `fs.mkdtemp(os.tmpdir())`, aplique uma única mudança e chame `validatePackageDir`. Testes de `validate-package.test.ts`: `validates the sample package with the item counts` (`themes: 1, topics: 2, lessons: 1, questions: 2, cards: 3, essays: 1, mockExams: 1`), `reports the path and the reason of the single invalid item` (só `questions/divisao-001.yaml#/answer` na lista depois de remover o `answer`, o caso do CB-03), `reports a lesson referencing a missing topic`, `reports a mock exam area without weight`, `reports media whose content is not webp or avif` e `reports a file name different from the item id`. Testes de `cli.test.ts`, chamando `runCli(argv, io)` com um `io` em memória: `exits with 0 and prints the counts for a valid package` e `exits with 1 and prints one line per issue`. Confira: os dois arquivos falham por import ausente.
14. `packages/package-schema/src/validate/load-package.ts` (criar): `loadPackage(dir)` lê `manifest.json` (JSON) e os `.yaml` de `themes/`, `lessons/`, `questions/`, `cards/`, `essays/` e `mock-exams/` (com `yaml` `parse`), e lista `media/`; devolve `{ manifest, items: { kind, path, data }[], media: { path, bytes }[], issues }`, com um problema para arquivo fora dessas pastas, extensão errada ou YAML inválido. Caminhos sempre relativos à raiz do pacote, com `/`.
15. `packages/package-schema/src/validate/validate-package.ts` (criar): `validatePackageDir(dir): Promise<ValidationResult>`, com `ValidationResult = { ok: boolean; issues: PackageIssue[]; counts: PackageCounts }` e `PackageIssue = { path: string; reason: string }`. Compila os schemas uma vez com Ajv 2020 (`allErrors: true`, `strict: true`) e `ajv-formats`, valida cada item pelo schema do tipo e converte cada erro em `{ path: "<arquivo>#<instancePath>", reason: <message do Ajv> }`; depois chama `checkReferences`. `ok` só é `true` sem nenhum problema ([project/content-package-03]).
16. `packages/package-schema/src/validate/check-references.ts` (criar): `checkReferences(pkg): PackageIssue[]` confere: nome do arquivo igual ao `id`; `topic` de lição, questão e cartão existente num tema; `question` do simulado existente; toda `area` do simulado presente em `area_weights`; `src` de bloco `media` existente em `media/`; e a assinatura de cada mídia (`RIFF....WEBP` nos bytes 0 a 11, ou `ftypavif` nos bytes 4 a 11). Cada função com uma responsabilidade e o arquivo com até 200 linhas ([project/code-style-10]).
17. `packages/package-schema/src/index.ts` e `packages/package-schema/src/cli.ts` (criar): `index.ts` exporta `SCHEMA_VERSION = '1.0.0'`, os tipos de `./generated/`, `validatePackageDir` e os tipos do resultado. `cli.ts` começa com `#!/usr/bin/env node`, exporta `runCli(argv: string[], io: { out: (line: string) => void; err: (line: string) => void }): Promise<number>` e, quando executado, chama `process.exit(await runCli(process.argv.slice(2), ...))`. Sem argumento: `uso: synestia-validate-package <pasta>` e código 2. Pacote válido: `pacote válido: <pasta>` e uma linha `temas: 1, tópicos: 2, lições: 1, questões: 2, cartões: 3, propostas: 1, simulados: 1`, código 0. Inválido: `pacote inválido: <n> problema(s)` e uma linha `<path>: <reason>` por problema, código 1. Confira: `pnpm --filter @synestia/package-schema exec vitest run` passa os 16 testes.
18. `skills/synestia-content-package/SKILL.md` (criar): frontmatter `name: synestia-content-package` e `description` (gera pacotes de conteúdo do Synestia válidos pelo schema v1, a partir de um tema ou de um material); seções, em pt-br: "Quando usar"; "Estrutura do pacote" (as pastas e o manifesto, com `schema_version: "1.0.0"`); "Campos por arquivo" (um bloco YAML de exemplo por tipo, copiado do pacote de exemplo, e a lista dos 8 blocos da lição); "Regras" (`provenance: ai_unreviewed` em todo item gerado por IA, `source` e `year` em toda questão, nenhuma questão de prova oficial sem licença, exatamente 5 alternativas, 3 dicas na ordem enunciado, qual conta e a conta, `solution_lines` com `why`, números com vírgula decimal, mídia só WebP ou AVIF com `alt`); "Passos" (escrever os arquivos numa pasta, rodar `node packages/package-schema/dist/cli.js <pasta>`, corrigir cada linha de problema até `pacote válido`, e só então compactar com `cd <pasta> && zip -r ../<package_id>-<version>.zip .`); e "Mudanças no schema" (subir a versão e atualizar esta skill na mesma tarefa, [project/development-methodology-03]). Confira: o arquivo tem o frontmatter e as seis seções.
19. Rode a Verificação inteira e confira código de saída 0.
