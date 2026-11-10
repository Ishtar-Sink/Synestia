### Ler

- `vostok/work/specs/refined/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` (seções "Detalhes técnicos" do rascunho incorporadas em "Contratos e interfaces", "Componentes afetados" e "Requisitos não funcionais")
- `vostok/rules/project/architecture.md`
- `vostok/rules/project/stack.md`
- `vostok/rules/project/code-style.md`
- `vostok/rules/project/development-methodology.md`
- `vostok/rules/project/language.md`
- `../vega/package.json` (versão do Node, do pnpm e do TypeScript usados no ecossistema)
- `../vega/eslint.config.js` (regras de lint de referência)

### Mudar

- `Cargo.toml` (criar): workspace Cargo com `members = ["apps/server"]`, `resolver = "3"` e lints de workspace (`unsafe_code = "forbid"`, clippy pedantic em `warn`).
- `package.json` (criar): raiz privada do workspace pnpm, com `packageManager: pnpm@11.21.0`, `engines.node: ">=22"` e os scripts `lint`, `typecheck`, `test`, `build` e `format:check` que delegam aos pacotes por `pnpm -r`.
- `pnpm-workspace.yaml` (criar): pacotes `apps/web` e `packages/*`.
- `.github/workflows/ci.yml` (criar): jobs `rust` (fmt, clippy `-D warnings`, test, `cargo deny check`) e `web` (install com lockfile, lint, typecheck, test, `pnpm audit --audit-level high`), disparados em push e pull request.
- `docs/glossario.md` (criar): glossário pt-br ↔ en dos termos do domínio ([project/language-07]).

### Passos

1. `Cargo.toml` (criar): escreva o workspace com `[workspace] members = ["apps/server"]`, `resolver = "3"`, `[workspace.package] edition = "2024"`, `license = "AGPL-3.0-only"`, e `[workspace.lints.rust] unsafe_code = "forbid"`, `[workspace.lints.clippy] pedantic = { level = "warn", priority = -1 }`. Confira: `cargo metadata --no-deps --format-version 1 >/dev/null` falha só por `apps/server` ainda não existir (mensagem `failed to load manifest for workspace member`), o que é esperado até a TASK-04.
2. `package.json` (criar): `{"name": "synestia", "private": true, "packageManager": "pnpm@11.21.0", "engines": {"node": ">=22"}, "scripts": {"lint": "pnpm -r --if-present lint", "typecheck": "pnpm -r --if-present typecheck", "test": "pnpm -r --if-present test", "build": "pnpm -r --if-present build", "format:check": "pnpm -r --if-present format:check"}}`. Confira: `pnpm -r --if-present lint` termina com código 0 (sem pacotes ainda).
3. `pnpm-workspace.yaml` (criar): `packages: ["apps/web", "packages/*"]`. Confira: `pnpm install` termina com código 0 e cria `pnpm-lock.yaml`.
4. `.github/workflows/ci.yml` (criar): workflow `CI` com `on: [push, pull_request]` e dois jobs em `ubuntu-latest`:
   - `rust`: `actions/checkout@v4`, `dtolnay/rust-toolchain@stable` com `rustfmt, clippy`, e os passos `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `cargo deny check` (instalado com `taiki-e/install-action@cargo-deny`). Cada passo do job `rust` tem `if: hashFiles('apps/server/Cargo.toml') != ''`, para a CI passar antes da TASK-04.
   - `web`: `actions/checkout@v4`, `pnpm/action-setup@v4`, `actions/setup-node@v4` com `node-version: 22` e `cache: pnpm`, e os passos `pnpm install --frozen-lockfile`, `pnpm lint`, `pnpm typecheck`, `pnpm test` e `pnpm audit --audit-level high`.
   Confira: `python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/ci.yml'))"` termina com código 0.
5. `docs/glossario.md` (criar): título "Glossário" e uma tabela `| pt-br | en | Definição |` com, no mínimo: Tema ↔ `Theme`, Tópico ↔ `Topic`, Lição ↔ `Lesson`, Passo ↔ `Step`, Pergunta intermediária ↔ `CheckQuestion`, Questão ↔ `Question`, Dica ↔ `Hint`, Resolução ↔ `WorkedSolution`, Cartão ↔ `Card`, Revisão ↔ `Review`, Caderno de erros ↔ `MistakeLog`, Motivo do erro ↔ `MistakeReason`, Simulado ↔ `MockExam`, Tentativa ↔ `Attempt`, Redação ↔ `Essay`, Proposta ↔ `EssayPrompt`, Pacote de conteúdo ↔ `ContentPackage`, Procedência ↔ `Provenance`, Missão do dia ↔ `DailyMission`, Data-alvo ↔ `TargetDate`, Domínio ↔ `Mastery`, Conta armada ↔ `ColumnArithmetic`. Confira: a tabela renderiza no visualizador de Markdown.
6. Rode a Verificação inteira e confira código de saída 0.
