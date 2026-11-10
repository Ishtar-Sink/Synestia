# API

Define o contrato HTTP entre o servidor e o aplicativo do Synestia.

[project/api-01]: REST com JSON sob `/api/v1`.
[project/api-02]: O OpenAPI é gerado do código Rust (`utoipa`) e os tipos TypeScript são gerados dele; o frontend não escreve tipos da API à mão.
[project/api-03]: Erros num formato único, `application/problem+json` (RFC 9457), com código estável.
[project/api-04]: Ids públicos em UUID v7; nunca expor um id sequencial.
[project/api-05]: A sincronização offline é idempotente: reenviar um lote não duplica revisões, respostas nem entradas do caderno de erros.
