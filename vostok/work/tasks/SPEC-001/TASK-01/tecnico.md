<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Monorepo com Cargo workspace e pnpm workspaces ([project/architecture-01]), sem código de produto: só a raiz, a CI e o glossário. Os membros (`apps/server`, `apps/web`, `packages/*`) são criados pelas TASK-02, TASK-04 e TASK-05.

**Decisões:**
- **Lints no workspace Cargo** (`[workspace.lints]`), herdados por cada crate com `lints.workspace = true`, em vez de repetir `#![forbid(unsafe_code)]` em cada crate. Cumpre [project/code-style-04] num lugar só.
- **Passos do job `rust` condicionados** a `apps/server/Cargo.toml` existir, para a CI passar já nesta tarefa. A alternativa, adiar a CI para depois da TASK-04, deixaria as tarefas da onda 2 sem conferência.
- **`pnpm -r --if-present`** nos scripts da raiz, em vez de Turborepo ou Nx: o monorepo é pequeno, e uma ferramenta a mais pede justificativa ([project/stack-11]).
- **Lighthouse e cobertura** (RNF-04, RNF-13) entram na CI quando existir o que medir, nas TASK-05 e TASK-04.

**O que foi feito.**
- `Cargo.toml`: workspace com `members = ["apps/server"]`, `resolver = "3"`, `edition = "2024"`, licença `AGPL-3.0-only`, `unsafe_code = "forbid"` e clippy pedantic em `warn`.
- `package.json` e `pnpm-workspace.yaml`: raiz privada com `pnpm@11.21.0` e Node `>=22` (os mesmos da Vega), scripts que delegam por `pnpm -r --if-present`, e os pacotes `apps/web` e `packages/*`. O `pnpm install` gerou o `pnpm-lock.yaml`, commitado junto porque o job `web` instala com `--frozen-lockfile`.
- `.github/workflows/ci.yml`: workflow `CI` com os jobs `rust` e `web`. No `rust`, o checkout fica fora da condição; a instalação do toolchain, do `cargo-deny` e os quatro comandos só rodam com `apps/server/Cargo.toml`.
- `docs/glossario.md`: tabela pt-br ↔ en com os 22 termos pedidos e uma definição curta de cada; os motivos do erro seguem a RN-06 ao pé da letra.

**Verificação.** `pnpm install`, `pnpm -r --if-present lint` e `test` com código 0 (ainda sem pacotes); o YAML da CI com os jobs `['rust', 'web']`; a primeira execução no GitHub (commit `811319f`) passou em 18 s, com `rust` em 6 s e `web` em 16 s. Baseline e regressão sem diferença.

**Pontos de atenção.**
- O `cargo metadata` falha até a TASK-04 criar `apps/server/Cargo.toml`; por isso a verificação desta tarefa não roda `cargo`.
- Não há `.gitignore` na raiz até a TASK-04: o `node_modules/` aparece como não rastreado e não deve ser commitado.
- O GitHub avisa que `actions/checkout@v4`, `actions/setup-node@v4` e `pnpm/action-setup@v4` ainda usam Node 20, obsoleto nos runners; vale subir as versões numa tarefa futura.

**Referências da spec.** "Componentes afetados" (`Cargo.toml`, `package.json`, `pnpm-workspace.yaml`, `.github/workflows/ci.yml`, `docs/glossario.md`), RNF-14 e RNF-15.

**Arquivos em comum com a onda.** Nenhum: a TASK-01 é a única da onda 1.
