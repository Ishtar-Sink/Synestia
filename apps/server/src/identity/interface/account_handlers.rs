//! `/api/v1/account`: perfil, 2FA, data-alvo, inatividade, exportação e exclusão.

#![allow(
    clippy::missing_errors_doc,
    reason = "os erros estão nas respostas do utoipa"
)]

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::CookieJar;

use super::current_account::{CurrentAccount, PendingAccount};
use super::dto::{
    DeleteAccountRequest, ExportFormat, ExportQuery, ProfileDto, SessionTimeoutRequest,
    TargetDateRequest, TotpRequest, TotpResponse, parse_date,
};
use super::problem_mapping::IdentityProblem;
use super::session_cookie::cleared_session_cookie;
use crate::http::problem::Problem;
use crate::http::state::AppState;
use crate::identity::application::account_settings as settings;
use crate::identity::application::personal_data::{delete_account, export_personal_data};
use crate::identity::application::totp::{confirm_totp, start_totp};

#[utoipa::path(
    get,
    path = "/account",
    responses((status = 200, body = ProfileDto), (status = 403, body = Problem))
)]
pub async fn get_profile(
    State(state): State<AppState>,
    account: CurrentAccount,
) -> Result<Json<ProfileDto>, IdentityProblem> {
    Ok(Json(
        settings::profile(&state, account.account_id).await?.into(),
    ))
}

#[utoipa::path(
    post,
    path = "/account/totp",
    request_body = TotpRequest,
    responses((status = 200, body = TotpResponse), (status = 422, body = Problem))
)]
pub async fn totp_step(
    State(state): State<AppState>,
    account: PendingAccount,
    Json(body): Json<TotpRequest>,
) -> Result<Json<TotpResponse>, IdentityProblem> {
    let response = match body {
        TotpRequest::Start => {
            let enrollment = start_totp(&state, account.account_id).await?;
            TotpResponse {
                secret: Some(enrollment.secret_base32),
                otpauth_uri: Some(enrollment.otpauth_uri),
                qr_png_base64: Some(enrollment.qr_png_base64),
                recovery_codes: None,
            }
        }
        TotpRequest::Confirm { code } => {
            let codes = confirm_totp(&state, account.account_id, account.session_id, &code).await?;
            TotpResponse {
                recovery_codes: Some(codes),
                ..TotpResponse::default()
            }
        }
    };
    Ok(Json(response))
}

#[utoipa::path(
    put,
    path = "/account/target-date",
    request_body = TargetDateRequest,
    responses((status = 204), (status = 422, body = Problem))
)]
pub async fn put_target_date(
    State(state): State<AppState>,
    account: CurrentAccount,
    Json(body): Json<TargetDateRequest>,
) -> Result<StatusCode, IdentityProblem> {
    let date = parse_date(&body.date)?;
    settings::set_target_date(&state, account.account_id, &body.exam_name, date).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/account/target-date", responses((status = 204)))]
pub async fn remove_target_date(
    State(state): State<AppState>,
    account: CurrentAccount,
) -> Result<StatusCode, IdentityProblem> {
    settings::clear_target_date(&state, account.account_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/account/session-timeout",
    request_body = SessionTimeoutRequest,
    responses((status = 204), (status = 422, body = Problem))
)]
pub async fn put_session_timeout(
    State(state): State<AppState>,
    account: CurrentAccount,
    Json(body): Json<SessionTimeoutRequest>,
) -> Result<StatusCode, IdentityProblem> {
    settings::set_session_timeout(&state, account.account_id, body.minutes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/account/export",
    params(ExportQuery),
    responses((status = 200, description = "Arquivo JSON ou ZIP de CSV"))
)]
pub async fn export_data(
    State(state): State<AppState>,
    account: CurrentAccount,
    Query(query): Query<ExportQuery>,
) -> Result<Response, IdentityProblem> {
    let export = export_personal_data(&state, account.account_id).await?;
    let (bytes, content_type, filename) = match query.format.unwrap_or_default() {
        ExportFormat::Json => (
            serde_json::to_vec_pretty(&export.to_json()).unwrap_or_default(),
            "application/json",
            "synestia-dados.json",
        ),
        ExportFormat::Csv => (
            export.to_csv_zip()?,
            "application/zip",
            "synestia-dados-csv.zip",
        ),
    };
    let disposition = format!("attachment; filename=\"{filename}\"");
    let mut response = bytes.into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    if let Ok(value) = HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, value);
    }
    Ok(response)
}

#[utoipa::path(
    delete,
    path = "/account",
    request_body = DeleteAccountRequest,
    responses((status = 204), (status = 401, body = Problem), (status = 429, body = Problem))
)]
pub async fn remove_account(
    State(state): State<AppState>,
    account: CurrentAccount,
    Json(body): Json<DeleteAccountRequest>,
) -> Result<(StatusCode, CookieJar), IdentityProblem> {
    delete_account(
        &state,
        account.account_id,
        &body.password,
        body.totp.as_deref(),
    )
    .await?;
    let jar = CookieJar::new().add(cleared_session_cookie(state.config.uses_tls()));
    Ok((StatusCode::NO_CONTENT, jar))
}
