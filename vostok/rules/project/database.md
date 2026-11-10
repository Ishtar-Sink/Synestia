# Banco de dados

Define a modelagem, a integridade e o desempenho do PostgreSQL do Synestia.

[project/database-01]: Toda tabela de entidade tem `id` (UUID v7), `created_at` e `updated_at`.
[project/database-02]: Log completo e imutável de revisões (item, nota de 1 a 4 e momento) desde o primeiro dia, para trocar o algoritmo ou otimizar os parâmetros sem perder histórico.
[project/database-03]: Integridade no banco com FK, `CHECK` e `UNIQUE`, além da validação na aplicação.
[project/database-04]: Índice em toda chave estrangeira e em todo filtro frequente.
[project/database-05]: Dados sensíveis (socioeconômicos, raça/cor) em tabelas separadas, de acesso restrito e criptografados ([project/security-11]).
[project/database-06]: Todo item de conteúdo guarda fonte, ano, licença e procedência (autoral, importado, gerado por IA revisado ou não revisado).
[project/database-07]: Row Level Security do PostgreSQL como segunda camada de isolamento entre pessoas e turmas.
