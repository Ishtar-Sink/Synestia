## Registro de execução

| # | Data | Etapa | Resultado | Detalhe |
|---|---|---|---|---|
| 1 | 2026-11-11 | início | in_progress | aprovada em 2026-11-10T23:41:03Z; modelo: claude-opus-5-5 |
| 2 | 2026-11-11 | baseline | coletado | 4 comando(s); códigos de saída: 0, 1, 0, 0 |
| 3 | 2026-11-11 | ajuste | in_progress | Mudar: Cargo.lock; Passo 1: versões fixadas e multipart no reqwest; Passos 3, 4 e 5: colunas title e summary, id_mismatch e ParsedPackage; Passo 8: Registry com URI base e ponteiro do campo obrigatório; Passo 9: área provisória .partial; Passo 10: ano nulo do manifesto e src da mídia por URL; Passo 12: get_mock_exam e get_essay_prompt; Passo 13: PackageInvalidProblem, limite com margem e nosniff global; Passos 16 a 18: contagem dos tópicos, dead_code e pasta media ausente; Verificação: openapi_refs |
| 4 | 2026-11-11 | ajuste | in_progress | Mudar: domain/catalog.rs, domain/references_tests.rs, infrastructure/package_parser.rs, infrastructure/item_repository.rs, infrastructure/exam_repository.rs e interface/catalog_dto.rs criados pela divisão dos módulos acima de 200 linhas; tecnico.md com o Ajuste 2 |
| 5 | 2026-11-11 | evidências antecipadas | geradas | 3 evidências; a conferir: EV-01 content-unit.txt, EV-02 content-import.txt, EV-03 content-catalog.txt |
| 6 | 2026-11-11 | execução | executed | evidências antecipadas geradas sem erro |
| 7 | 2026-11-11 | conferência | usuário | EV-01 content-unit.txt conferida pelo usuário (sha256 5f170063) |
| 8 | 2026-11-11 | conferência | usuário | EV-02 content-import.txt conferida pelo usuário (sha256 ebba9bf6) |
| 9 | 2026-11-11 | conferência | usuário | EV-03 content-catalog.txt conferida pelo usuário (sha256 0baa3c7f) |
| 10 | 2026-11-11 | testes | passed | Verificação sem falhas; saída em validation/tests.out |
| 11 | 2026-11-11 | regressão | passed | 2 comando(s) iguais ao baseline; 1 com acréscimo; 1 mudança(s) esperada(s) |
| 12 | 2026-11-11 | evidências | pending | evidência sem conferência humana; mudou: EV-01 content-unit.txt, EV-02 content-import.txt, EV-03 content-catalog.txt |
| 13 | 2026-11-11 | conferência | usuário | EV-01 content-unit.txt conferida pelo usuário (sha256 4e57056d) |
| 14 | 2026-11-11 | conferência | usuário | EV-02 content-import.txt conferida pelo usuário (sha256 e3202231) |
| 15 | 2026-11-11 | conferência | usuário | EV-03 content-catalog.txt conferida pelo usuário (sha256 5fa389c0) |
| 16 | 2026-11-11 | evidências | passed | 3 evidência(s) em TASK-08/evidencias/ |
| 17 | 2026-11-11 | testes | passed | Verificação sem falhas; saída em validation/tests.out |
| 18 | 2026-11-11 | regressão | passed | 2 comando(s) iguais ao baseline; 1 com acréscimo; 1 mudança(s) esperada(s) |
| 19 | 2026-11-11 | evidências | passed | 3 evidência(s) em TASK-08/evidencias/; conferida(s) mantida(s): EV-01 content-unit.txt, EV-02 content-import.txt, EV-03 content-catalog.txt |
| 20 | 2026-11-11 | conclusão | done | testes, regressão e evidências passed; critérios de conclusão marcados |

## Histórico de ajustes

| # | Data | Origem | Resumo |
|---|---|---|---|
| 1 | 2026-11-11 | agente | Mudar: Cargo.lock; Passo 1: versões fixadas e multipart no reqwest; Passos 3, 4 e 5: colunas title e summary, id_mismatch e ParsedPackage; Passo 8: Registry com URI base e ponteiro do campo obrigatório; Passo 9: área provisória .partial; Passo 10: ano nulo do manifesto e src da mídia por URL; Passo 12: get_mock_exam e get_essay_prompt; Passo 13: PackageInvalidProblem, limite com margem e nosniff global; Passos 16 a 18: contagem dos tópicos, dead_code e pasta media ausente; Verificação: openapi_refs |
| 2 | 2026-11-11 | agente | Mudar: domain/catalog.rs, domain/references_tests.rs, infrastructure/package_parser.rs, infrastructure/item_repository.rs, infrastructure/exam_repository.rs e interface/catalog_dto.rs criados pela divisão dos módulos acima de 200 linhas; tecnico.md com o Ajuste 2 |
