//! Rotas do contexto de identidade, relativas a `/api/v1`.

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::{account_handlers as account, session_handlers as sessions, setup_handlers as setup};
use crate::http::state::AppState;

#[must_use]
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(setup::setup_status, setup::create_setup))
        .routes(routes!(
            sessions::create_session,
            sessions::list_account_sessions
        ))
        .routes(routes!(sessions::delete_session))
        .routes(routes!(account::get_profile, account::remove_account))
        .routes(routes!(account::totp_step))
        .routes(routes!(
            account::put_target_date,
            account::remove_target_date
        ))
        .routes(routes!(account::put_session_timeout))
        .routes(routes!(account::export_data))
}
