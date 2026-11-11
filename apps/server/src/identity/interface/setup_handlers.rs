//! `GET`/`POST /api/v1/setup`: o primeiro acesso.

#![allow(
    clippy::missing_errors_doc,
    reason = "os erros estão nas respostas do utoipa"
)]

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum_extra::extract::cookie::CookieJar;

use super::dto::{SessionCreated, SetupRequest, SetupStatus};
use super::problem_mapping::IdentityProblem;
use super::session_cookie::session_cookie;
use crate::http::problem::Problem;
use crate::http::state::AppState;
use crate::identity::application::setup::{SetupInput, setup, setup_needed};

/// Limita o que se guarda do `User-Agent`, só para a pessoa reconhecer o aparelho.
pub fn user_agent_of(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(|text| text.chars().take(200).collect())
}

#[utoipa::path(
    get,
    path = "/setup",
    responses((status = 200, body = SetupStatus))
)]
pub async fn setup_status(
    State(state): State<AppState>,
) -> Result<Json<SetupStatus>, IdentityProblem> {
    Ok(Json(SetupStatus {
        needed: setup_needed(&state).await?,
    }))
}

#[utoipa::path(
    post,
    path = "/setup",
    request_body = SetupRequest,
    responses(
        (status = 201, body = SessionCreated),
        (status = 409, body = Problem),
        (status = 422, body = Problem),
        (status = 429, body = Problem),
    )
)]
pub async fn create_setup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SetupRequest>,
) -> Result<(StatusCode, CookieJar, Json<SessionCreated>), IdentityProblem> {
    let user_agent = user_agent_of(&headers);
    let opened = setup(
        &state,
        &SetupInput {
            name: &body.name,
            email: &body.email,
            password: &body.password,
            time_zone: &body.time_zone,
            user_agent: user_agent.as_deref(),
        },
    )
    .await?;
    let jar = CookieJar::new().add(session_cookie(opened.token, state.config.uses_tls()));
    let created = SessionCreated {
        session_id: opened.session_id,
        totp_verified: opened.totp_verified,
    };
    Ok((StatusCode::CREATED, jar, Json(created)))
}
