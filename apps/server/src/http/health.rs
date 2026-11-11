//! Checagem de saúde da instância e do banco.

use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

use super::problem::Problem;
use super::state::AppState;

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    status: &'static str,
    database: &'static str,
}

#[utoipa::path(
    get,
    path = "/healthz",
    responses(
        (status = 200, body = HealthResponse),
        (status = 503, body = Problem)
    )
)]
pub async fn healthz(State(state): State<AppState>) -> Response {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => Json(HealthResponse {
            status: "ok",
            database: "ok",
        })
        .into_response(),
        Err(error) => {
            tracing::error!(error = %error, "database health check failed");
            Problem::database_unavailable().into_response()
        }
    }
}
