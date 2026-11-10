### Ler

- `vostok/work/specs/refined/SPEC-001-mvp-pessoal-do-synestia-para-a-prova-de-06-12.md` (RF-61 a RF-63, CB-17, CT-34 e, em "Contratos e interfaces", `GET /api/v1/essays/{id}/draft`, `PUT /api/v1/essays/{id}/draft` e o arquivo `essays/<id>.yaml` do pacote)
- `vostok/rules/project/architecture.md` ([project/architecture-10])
- `vostok/rules/project/database.md`
- `vostok/rules/project/api.md`
- `vostok/rules/project/code-style.md`
- `vostok/rules/project/testing.md`
- `apps/server/src/lib.rs`
- `apps/server/src/http/router.rs`
- `apps/server/src/http/state.rs` (`AppState`, `Clock`, `IdGenerator`)
- `apps/server/src/http/problem.rs`
- `apps/server/src/identity/interface/current_account.rs`
- `apps/server/src/identity/` (exemplo de contexto completo)
- `apps/server/src/content/application/` (serviço de catálogo da TASK-08 que confere se uma proposta de redação existe)
- `apps/server/migrations/` (as migrações `20261111060000_*` e `20261111080000_*`: nomes das tabelas de contas e de propostas de redação)
- `apps/server/tests/support/mod.rs` (`spawn_app()`, `FixedClock`, `PgPool`)
- `apps/server/tests/` (os testes `identity_*` e `content_*`: como autenticar com TOTP e importar `fixtures/sample-package/`)
- `fixtures/sample-package/essays/`

### Mudar

- `apps/server/migrations/20261111130000_essays_drafts.sql` (criar): tabela `essay_drafts`, um rascunho por conta e proposta.
- `apps/server/src/essays/mod.rs` (criar): módulo do contexto `essays`.
- `apps/server/src/essays/domain/mod.rs` (criar): reexporta o domínio.
- `apps/server/src/essays/domain/draft.rs` (criar): `EssayDraft`, a validação do texto e das palavras por linha e `DraftError`, com testes.
- `apps/server/src/essays/application/mod.rs` (criar): trait `DraftRepository` e `DraftServiceError`.
- `apps/server/src/essays/application/save_draft.rs` (criar): grava o rascunho, substituindo o anterior.
- `apps/server/src/essays/application/get_draft.rs` (criar): lê o rascunho ou devolve o vazio.
- `apps/server/src/essays/infrastructure/mod.rs` (criar): reexporta a infraestrutura.
- `apps/server/src/essays/infrastructure/pg_draft_repository.rs` (criar): `PgDraftRepository` com `sqlx`.
- `apps/server/src/essays/interface/mod.rs` (criar): reexporta a interface.
- `apps/server/src/essays/interface/dto.rs` (criar): corpos de requisição e resposta com `ToSchema`.
- `apps/server/src/essays/interface/routes.rs` (criar): `routes()` com `GET` e `PUT /api/v1/essays/{id}/draft`.
- `apps/server/tests/essays_drafts.rs` (criar): integração do salvamento e da leitura do rascunho (RF-63).
- `apps/server/src/lib.rs` (alterar): acrescenta `pub mod essays;`.
- `apps/server/src/http/router.rs` (alterar): acrescenta `.merge(crate::essays::interface::routes::routes())`.

### Passos

Nos arquivos abaixo, as tabelas de contas e de propostas de redação são as criadas pelas migrações `20261111060000_*` (TASK-06) e `20261111080000_*` (TASK-08); o texto usa `accounts` e `essay_prompts`, e você troca pelo nome que estiver nelas. O `{id}` das rotas é o id da proposta (`essays/<id>.yaml` do pacote). Nenhum `unwrap`/`expect` fora de `#[cfg(test)]`; nada de `sqlx` ou `axum` em `domain`.

1. `apps/server/migrations/20261111130000_essays_drafts.sql` (criar): tabela `essay_drafts` com `id uuid PRIMARY KEY`, `account_id uuid NOT NULL REFERENCES accounts(id) ON DELETE CASCADE`, `essay_prompt_id uuid NOT NULL REFERENCES essay_prompts(id) ON DELETE RESTRICT`, `text text NOT NULL CHECK (char_length(text) <= 20000)`, `words_per_line smallint NOT NULL CHECK (words_per_line BETWEEN 10 AND 12)`, `created_at timestamptz NOT NULL DEFAULT now()`, `updated_at timestamptz NOT NULL DEFAULT now()` e `CONSTRAINT essay_drafts_one_per_prompt UNIQUE (account_id, essay_prompt_id)`; índice `essay_drafts_essay_prompt_id_idx (essay_prompt_id)` (o índice da conta já vem do `UNIQUE`). Confira: a migração é aplicada pelo `spawn_app()` nos testes do passo 4.
2. `apps/server/src/essays/domain/draft.rs` (criar): primeiro o `#[cfg(test)] mod tests` com:
   - `accepts_words_per_line_between_10_and_12`: 10, 11 e 12 aceitos.
   - `rejects_words_per_line_outside_the_range`: 9 e 13 → `DraftError::InvalidWordsPerLine`.
   - `rejects_text_over_the_limit`: 20.001 caracteres → `DraftError::TextTooLong`; 20.000 aceitos.
   - `empty_draft_uses_the_default_words_per_line`: `EssayDraft::empty(prompt_id)` tem texto vazio, `words_per_line` 11 e `updated_at` `None`.
   Depois `pub const MAX_DRAFT_CHARS: usize = 20_000`, `pub const DEFAULT_WORDS_PER_LINE: u8 = 11`, `pub struct EssayDraft { essay_prompt_id: Uuid, text: String, words_per_line: u8, updated_at: Option<OffsetDateTime> }` com `EssayDraft::new(essay_prompt_id, text, words_per_line) -> Result<Self, DraftError>` (conta caracteres com `chars().count()`) e `EssayDraft::empty(essay_prompt_id)`, e `#[derive(thiserror::Error)] pub enum DraftError { InvalidWordsPerLine, TextTooLong }`. Confira, depois do passo 3: `cargo test -p synestia-server --lib essays::domain::draft`.
3. `apps/server/src/essays/domain/mod.rs`, `apps/server/src/essays/mod.rs` (criar) e `apps/server/src/lib.rs` (alterar): `domain/mod.rs` declara e reexporta `draft`; `essays/mod.rs` declara `domain`, `application`, `infrastructure` e `interface` (crie agora vazios os `mod.rs` das três últimas, preenchidos nos passos 5, 6 e 7); em `lib.rs`, acrescente `pub mod essays;`. Confira: `cargo test -p synestia-server --lib essays::` passa com os 4 testes do passo 2.
4. `apps/server/tests/essays_drafts.rs` (criar): com `mod support;` e um helper local `async fn app_with_essay_prompt()` que sobe `spawn_app()`, autentica com TOTP e importa `fixtures/sample-package/` como nos testes `identity_*` e `content_*`, e devolve o app e o id da primeira proposta de redação do pacote. Relógio fixo em `2026-11-21 14:00 UTC`. Testes:
   - `saves_and_reloads_the_draft` (RF-63): `PUT /api/v1/essays/{id}/draft` com `{ "text": "<220 palavras>", "words_per_line": 11 }` → `200` com o mesmo texto, `words_per_line` 11 e `updated_at` `2026-11-21T14:00:00Z`; um `GET` seguinte (como depois de recarregar a página) devolve o mesmo texto.
   - `each_save_replaces_the_previous_draft` (RF-63): dois `PUT` seguidos, o segundo com o relógio avançado 3 segundos → o `GET` devolve o segundo texto e o novo `updated_at`, e `SELECT count(*) FROM essay_drafts` é 1.
   - `get_without_a_draft_returns_an_empty_text`: `GET` antes de qualquer `PUT` → `200` com `text: ""`, `words_per_line: 11` e `updated_at: null`.
   - `rejects_an_invalid_draft`: `words_per_line` 13 → `422` com `code: "draft_invalid"`; texto de 20.001 caracteres → `422` com `code: "draft_too_long"`.
   - `unknown_prompt_returns_not_found`: id que não é de nenhuma proposta → `404` com `code: "essay_not_found"` no `GET` e no `PUT`.
   - `requires_authentication`: sem sessão → `401` com `code: "unauthenticated"`.
   Confira: `cargo test -p synestia-server --test essays_drafts` falha porque as rotas ainda não existem.
5. `apps/server/src/essays/application/mod.rs`, `save_draft.rs` e `get_draft.rs` (criar): em `mod.rs`, `pub trait DraftRepository: Send + Sync` com os métodos `async` (nativos da edição 2024) `find(account_id, essay_prompt_id) -> Result<Option<EssayDraft>, RepositoryError>` e `upsert(account_id, &EssayDraft, id: Uuid, now: OffsetDateTime) -> Result<EssayDraft, RepositoryError>`, e `#[derive(thiserror::Error)] pub enum DraftServiceError { Invalid(#[from] DraftError), EssayNotFound, Repository(#[from] RepositoryError) }`. `save_draft(repo, catalog, clock, ids, account_id, essay_prompt_id, text, words_per_line)`: proposta inexistente no serviço de catálogo da TASK-08 → `EssayNotFound`; `EssayDraft::new` valida; `upsert` com `clock.now()`. `get_draft(...)`: proposta inexistente → `EssayNotFound`; `find` ou, sem rascunho, `EssayDraft::empty`. Confira: `cargo check -p synestia-server`.
6. `apps/server/src/essays/infrastructure/pg_draft_repository.rs` e `infrastructure/mod.rs` (criar): `pub struct PgDraftRepository { pool: PgPool }` implementando `DraftRepository` com `sqlx::query_as` e `#[derive(sqlx::FromRow)]`; `upsert` é `INSERT INTO essay_drafts (...) VALUES (...) ON CONFLICT (account_id, essay_prompt_id) DO UPDATE SET text = EXCLUDED.text, words_per_line = EXCLUDED.words_per_line, updated_at = EXCLUDED.updated_at RETURNING ...`, com `created_at` e `updated_at` vindos do `now` do `Clock`. `RepositoryError` envolve `sqlx::Error` com `#[from]`. Confira: `cargo check -p synestia-server`.
7. `apps/server/src/essays/interface/dto.rs`, `routes.rs` e `mod.rs` (criar): DTOs com `serde` e `utoipa::ToSchema`: `SaveDraftRequest { text: String, words_per_line: u8 }` e `DraftResponse { essay_id: Uuid, text: String, words_per_line: u8, updated_at: Option<OffsetDateTime> }` (RFC 3339). Em `routes.rs`, `pub fn routes() -> OpenApiRouter<AppState>` com `GET /api/v1/essays/{id}/draft` e `PUT /api/v1/essays/{id}/draft` (ambos `200`), com `CurrentAccount` e `#[utoipa::path]`, e a conversão em `Problem`: `InvalidWordsPerLine` → `422 draft_invalid`, `TextTooLong` → `422 draft_too_long`, `EssayNotFound` → `404 essay_not_found`, `Repository` → `500 internal` com o erro só no `tracing`. Confira: `cargo check -p synestia-server`.
8. `apps/server/src/http/router.rs` (alterar): acrescente `.merge(crate::essays::interface::routes::routes())` junto dos outros contextos. Confira: `cargo test -p synestia-server --test essays_drafts` passa.
9. Rode a Verificação inteira e confira código de saída 0.
