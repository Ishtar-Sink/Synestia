## Registro de execução

| # | Data | Etapa | Resultado | Detalhe |
|---|---|---|---|---|
| 1 | 2026-11-11 | início | in_progress | aprovada em 2026-11-11T13:16:03Z; modelo: claude-sonnet-5-5 |
| 2 | 2026-11-11 | baseline | coletado | 3 comando(s); códigos de saída: 0, 0, 0 |
| 3 | 2026-11-11 | evidências antecipadas | geradas | 6 evidências; a conferir: math-formula-unit.txt, math-formula-e2e.txt, entry-without-katex.txt, formula-360-claro.png, formula-1280-escuro.png, formula-invalida-360-escuro.png |
| 4 | 2026-11-11 | execução | executed | evidências antecipadas geradas sem erro |
| 5 | 2026-11-11 | conferência | usuário | evidência math-formula-unit.txt conferida pelo usuário (sha256 9bcb01bd) |
| 6 | 2026-11-11 | conferência | usuário | evidência math-formula-e2e.txt conferida pelo usuário (sha256 57ffbc5c) |
| 7 | 2026-11-11 | conferência | usuário | evidência entry-without-katex.txt conferida pelo usuário (sha256 92948104) |
| 8 | 2026-11-11 | conferência | usuário | evidência formula-360-claro.png conferida pelo usuário (sha256 1d896428) |
| 9 | 2026-11-11 | conferência | usuário | evidência formula-1280-escuro.png conferida pelo usuário (sha256 82c9fb51) |
| 10 | 2026-11-11 | conferência | usuário | evidência formula-invalida-360-escuro.png conferida pelo usuário (sha256 2a5882f9) |
| 11 | 2026-11-11 | testes | passed | Verificação sem falhas; saída em validation/tests.out |
| 12 | 2026-11-11 | regressão | passed | 3 comando(s) iguais ao baseline |
| 13 | 2026-11-11 | evidências | passed | 6 evidência(s) em TASK-18/evidencias/; conferida(s) mantida(s): math-formula-unit.txt, math-formula-e2e.txt, entry-without-katex.txt, formula-360-claro.png, formula-1280-escuro.png, formula-invalida-360-escuro.png |
| 14 | 2026-11-11 | conclusão | done | testes, regressão e evidências passed; critérios de conclusão marcados |

## Histórico de ajustes

| # | Data | Origem | Resumo |
|---|---|---|---|
| 1 | 2026-11-11 | agente | Evidência entry-without-katex.txt passa a capturar o build e o check-entry-budget num comando só, para trazer budget: ok e forbidden text absent |
