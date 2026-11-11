//! Rotas do contexto de conteúdo, relativas a `/api/v1`.

use axum::extract::DefaultBodyLimit;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::{catalog_handlers as catalog, import_handler as import};
use crate::http::state::AppState;

/// Margem do envelope `multipart`; os 50 MiB valem para o arquivo, conferidos na leitura.
const IMPORT_BODY_LIMIT: usize = 51 * 1024 * 1024;

#[must_use]
pub fn routes() -> OpenApiRouter<AppState> {
    let import = OpenApiRouter::new()
        .routes(routes!(import::import_content_package))
        .layer(DefaultBodyLimit::max(IMPORT_BODY_LIMIT));
    OpenApiRouter::new()
        .merge(import)
        .routes(routes!(catalog::get_lesson))
        .routes(routes!(catalog::get_question))
        .routes(routes!(catalog::get_media))
}
