//! `POST`/`GET /api/v1/sessions` e `DELETE /api/v1/sessions/{id}`.

#![allow(
    clippy::missing_errors_doc,
    reason = "os erros estão nas respostas do utoipa"
)]

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use super::current_account::{CurrentAccount, PendingAccount};
use super::dto::{LoginRequest, SessionCreated, SessionDto};
use super::problem_mapping::IdentityProblem;
use super::session_cookie::{cleared_session_cookie, session_cookie};
use super::setup_handlers::user_agent_of;
use crate::http::problem::Problem;
use crate::http::state::AppState;
use crate::identity::application::login::{LoginInput, login};
use crate::identity::application::sessions::{list_sessions, revoke_session};

#[utoipa::path(
    post,
    path = "/sessions",
    request_body = LoginRequest,
    responses(
        (status = 201, body = SessionCreated),
        (status = 401, body = Problem),
        (status = 429, body = Problem),
    )
)]
pub async fn create_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<LoginRequest>,
) -> Result<(StatusCode, CookieJar, Json<SessionCreated>), IdentityProblem> {
    let user_agent = user_agent_of(&headers);
    let opened = login(
        &state,
        &LoginInput {
            email: &body.email,
            password: &body.password,
            totp: body.totp.as_deref(),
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

#[utoipa::path(
    get,
    path = "/sessions",
    responses((status = 200, body = Vec<SessionDto>), (status = 401, body = Problem))
)]
pub async fn list_account_sessions(
    State(state): State<AppState>,
    account: CurrentAccount,
) -> Result<Json<Vec<SessionDto>>, IdentityProblem> {
    let views = list_sessions(&state, account.account_id, account.session_id).await?;
    Ok(Json(views.into_iter().map(SessionDto::from).collect()))
}

#[utoipa::path(
    delete,
    path = "/sessions/{id}",
    params(("id" = Uuid, Path, description = "Id da sessão")),
    responses((status = 204), (status = 404, body = Problem))
)]
pub async fn delete_session(
    State(state): State<AppState>,
    account: PendingAccount,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, CookieJar), IdentityProblem> {
    revoke_session(&state, account.account_id, id).await?;
    let jar = if id == account.session_id {
        CookieJar::new().add(cleared_session_cookie(state.config.uses_tls()))
    } else {
        CookieJar::new()
    };
    Ok((StatusCode::NO_CONTENT, jar))
}
