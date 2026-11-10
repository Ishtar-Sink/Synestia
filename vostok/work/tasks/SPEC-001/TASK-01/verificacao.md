### Baseline

- `git ls-files -- docs/estudos docs/kt docs/prototipo README.md LICENSE | sort`
- `vostok spec list`

### Verificação

```bash
# evidência: workspace-pnpm.txt
pnpm install
pnpm -r --if-present lint
pnpm -r --if-present test
# evidência: ci-yaml.txt
python3 -c "import yaml; w=yaml.safe_load(open('.github/workflows/ci.yml')); print(sorted(w['jobs']))"
```

### Evidências

- `workspace-pnpm.txt` (automática, da verificação)
  - Título: Workspace pnpm instala e roda os scripts
  - Prova: o workspace pnpm é reconhecido e os scripts da raiz delegam aos pacotes sem erro, base do [project/architecture-01].
  - Trecho: `pnpm install` sem `ERR_PNPM` e os dois comandos `-r` terminando sem erro.
  - Falha: `ERR_PNPM_...` ou `No package.json` na saída.
- `ci-yaml.txt` (automática, da verificação)
  - Título: CI com os jobs de Rust e web
  - Prova: o workflow é YAML válido e tem os jobs `rust` e `web` ([project/development-methodology-07]).
  - Trecho: a linha `['rust', 'web']`.
  - Falha: `yaml.scanner.ScannerError` ou uma lista sem um dos jobs.
- `ci-run.png` (manual): print da primeira execução do workflow `CI` no GitHub, com os jobs `rust` e `web` verdes.
  - Título: Primeira execução da CI verde
  - Prova: a CI roda no GitHub e passa antes dos pacotes existirem.
  - Trecho: os dois jobs com o ícone de sucesso.
  - Falha: um job vermelho ou o workflow ausente da aba Actions.
