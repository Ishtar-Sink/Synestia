//! Rotas do contexto de administração, relativas a `/api/v1`.

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::backup_status;
use crate::http::state::AppState;

#[must_use]
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(backup_status::get_backup_status))
}
