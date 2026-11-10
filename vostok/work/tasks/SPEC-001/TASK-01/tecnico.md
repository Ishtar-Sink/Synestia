<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Monorepo com Cargo workspace e pnpm workspaces ([project/architecture-01]), sem código de produto: só a raiz, a CI e o glossário. Os membros (`apps/server`, `apps/web`, `packages/*`) são criados pelas TASK-02, TASK-04 e TASK-05.

**Decisões:**
- **Lints no workspace Cargo** (`[workspace.lints]`), herdados por cada crate com `lints.workspace = true`, em vez de repetir `#![forbid(unsafe_code)]` em cada crate. Cumpre [project/code-style-04] num lugar só.
- **Passos do job `rust` condicionados** a `apps/server/Cargo.toml` existir, para a CI passar já nesta tarefa. A alternativa, adiar a CI para depois da TASK-04, deixaria as tarefas da onda 2 sem conferência.
- **`pnpm -r --if-present`** nos scripts da raiz, em vez de Turborepo ou Nx: o monorepo é pequeno, e uma ferramenta a mais pede justificativa ([project/stack-11]).
- **Lighthouse e cobertura** (RNF-04, RNF-13) entram na CI quando existir o que medir, nas TASK-05 e TASK-04.

**Riscos.** O `cargo metadata` falha até a TASK-04 criar `apps/server/Cargo.toml`; por isso a verificação desta tarefa não roda `cargo`.

**Referências da spec.** "Componentes afetados" (`Cargo.toml`, `package.json`, `pnpm-workspace.yaml`, `.github/workflows/ci.yml`, `docs/glossario.md`), RNF-14 e RNF-15.

**Arquivos em comum com a onda.** Nenhum: a TASK-01 é a única da onda 1.
