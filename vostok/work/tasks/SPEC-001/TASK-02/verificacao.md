### Baseline

- `git ls-files -- docs/estudos docs/kt README.md LICENSE | sort`
- `python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print(sorted(w['jobs']))"`

### Verificação

```bash
pnpm install
pnpm --filter @synestia/package-schema gen:types
pnpm --filter @synestia/package-schema typecheck
pnpm --filter @synestia/package-schema lint
pnpm --filter @synestia/package-schema format:check
# evidência: schema-tests.txt
pnpm --filter @synestia/package-schema exec vitest run --reporter=verbose 2>&1 | grep -E '✓|×|Tests '
pnpm --filter @synestia/package-schema build
# evidência: sample-package-valid.txt
node packages/package-schema/dist/cli.js fixtures/sample-package
```

### Evidências

- `schema-tests.txt` (automática, da verificação)
  - Título: Testes do schema e do validador passam
  - Prova: os schemas aceitam o pacote de exemplo e recusam cada item inválido com caminho e motivo (RF-14, CT-11).
  - Trecho: as 16 linhas `✓`, entre elas `rejects a question without answer` e `reports the path and the reason of the single invalid item`, e `Tests  16 passed`.
  - Falha: uma linha `×` ou `Tests  ... failed`.
  - Requer: `packages/package-schema/tests/schema.test.ts`, `packages/package-schema/tests/validate-package.test.ts`, `packages/package-schema/tests/cli.test.ts`
- `sample-package-valid.txt` (automática, da verificação)
  - Título: Pacote de exemplo passa no schema publicado
  - Prova: o schema publicado em `packages/package-schema` valida o pacote de exemplo autoral (RF-14, CT-11).
  - Trecho: `pacote válido: fixtures/sample-package` e a linha `temas: 1, tópicos: 2, lições: 1, questões: 2, cartões: 3, propostas: 1, simulados: 1`.
  - Falha: `pacote inválido: ...` ou `Cannot find module`.
  - Requer: `packages/package-schema/src/cli.ts`, `fixtures/sample-package/manifest.json`
- `skill-pacote-gerado.txt` (manual): numa sessão nova do Claude Code, peça "use a skill `skills/synestia-content-package/SKILL.md` para gerar um pacote com um tema de frações, uma lição, duas questões e dois cartões em /tmp/pacote-fracoes" e anexe a saída de `node packages/package-schema/dist/cli.js /tmp/pacote-fracoes`.
  - Título: Pacote gerado pela skill passa na validação
  - Prova: seguindo só a skill, uma IA gera um pacote que o schema aceita (RF-15, CT-11).
  - Trecho: `pacote válido: /tmp/pacote-fracoes` e as contagens com 2 questões e 2 cartões.
  - Falha: `pacote inválido` com problemas que a skill não ensinou a evitar.
