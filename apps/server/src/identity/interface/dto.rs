//! Corpos de requisição e resposta da API de identidade.

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::{Date, OffsetDateTime};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::identity::application::account_settings::AccountProfile;
use crate::identity::application::sessions::SessionView;
use crate::identity::domain::errors::IdentityError;

const DATE_FORMAT: &[time::format_description::BorrowedFormatItem<'static>] =
    time::macros::format_description!("[year]-[month]-[day]");

/// Lê uma data `AAAA-MM-DD` do corpo.
///
/// # Errors
///
/// `InvalidInput` quando o texto não é uma data.
pub fn parse_date(raw: &str) -> Result<Date, IdentityError> {
    Date::parse(raw, DATE_FORMAT).map_err(|_| IdentityError::InvalidInput { field: "date" })
}

fn rfc3339(at: OffsetDateTime) -> String {
    at.format(&Rfc3339).unwrap_or_default()
}

#[derive(Serialize, ToSchema)]
pub struct SetupStatus {
    pub needed: bool,
}

#[derive(Deserialize, ToSchema)]
pub struct SetupRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub time_zone: String,
}

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub totp: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct SessionCreated {
    pub session_id: Uuid,
    pub totp_verified: bool,
}

#[derive(Serialize, ToSchema)]
pub struct SessionDto {
    pub id: Uuid,
    pub user_agent: Option<String>,
    pub created_at: String,
    pub last_seen_at: String,
    pub current: bool,
}

impl From<SessionView> for SessionDto {
    fn from(view: SessionView) -> Self {
        Self {
            id: view.id,
            user_agent: view.user_agent,
            created_at: rfc3339(view.created_at),
            last_seen_at: rfc3339(view.last_seen_at),
            current: view.current,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum TotpRequest {
    Start,
    Confirm { code: String },
}

/// Resposta do 2FA: o início traz o segredo e o QR; a confirmação traz os códigos de recuperação.
#[derive(Serialize, ToSchema, Default)]
pub struct TotpResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub otpauth_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_png_base64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_codes: Option<Vec<String>>,
}

#[derive(Serialize, ToSchema)]
pub struct ProfileDto {
    pub name: String,
    pub email: String,
    pub time_zone: String,
    pub session_idle_minutes: i16,
    pub target_exam_name: Option<String>,
    /// `AAAA-MM-DD`.
    pub target_date: Option<String>,
}

impl From<AccountProfile> for ProfileDto {
    fn from(profile: AccountProfile) -> Self {
        Self {
            name: profile.name,
            email: profile.email,
            time_zone: profile.time_zone,
            session_idle_minutes: profile.session_idle_minutes,
            target_exam_name: profile.target_exam_name,
            target_date: profile.target_date.map(|d| d.to_string()),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct TargetDateRequest {
    pub exam_name: String,
    /// `AAAA-MM-DD`.
    pub date: String,
}

#[derive(Deserialize, ToSchema)]
pub struct SessionTimeoutRequest {
    pub minutes: i32,
}

#[derive(Deserialize, ToSchema)]
pub struct DeleteAccountRequest {
    pub password: String,
    pub totp: Option<String>,
}

#[derive(Deserialize, ToSchema, Default, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    #[default]
    Json,
    Csv,
}

#[derive(Deserialize, IntoParams)]
pub struct ExportQuery {
    #[param(inline)]
    pub format: Option<ExportFormat>,
}
