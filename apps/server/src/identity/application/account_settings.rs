//! Perfil, data-alvo e tempo de inatividade da conta (RF-09, RF-06).

use time::Date;
use uuid::Uuid;

use crate::http::state::AppState;
use crate::identity::domain::account::{IdleTimeout, TargetDate};
use crate::identity::domain::errors::IdentityError;
use crate::identity::infrastructure::account_repository::{self as accounts, AccountRow};

pub struct AccountProfile {
    pub name: String,
    pub email: String,
    pub time_zone: String,
    pub session_idle_minutes: i16,
    pub target_exam_name: Option<String>,
    pub target_date: Option<Date>,
}

impl From<AccountRow> for AccountProfile {
    fn from(row: AccountRow) -> Self {
        Self {
            name: row.name,
            email: row.email.unwrap_or_default(),
            time_zone: row.time_zone,
            session_idle_minutes: row.session_idle_minutes,
            target_exam_name: row.target_exam_name,
            target_date: row.target_date,
        }
    }
}

/// # Errors
///
/// `Unauthenticated` quando a conta não existe mais.
pub async fn profile(state: &AppState, account_id: Uuid) -> Result<AccountProfile, IdentityError> {
    accounts::find_active_by_id(&state.db, account_id)
        .await?
        .map(AccountProfile::from)
        .ok_or(IdentityError::Unauthenticated)
}

/// # Errors
///
/// `InvalidInput` quando o nome da prova é inválido.
pub async fn set_target_date(
    state: &AppState,
    account_id: Uuid,
    exam_name: &str,
    date: Date,
) -> Result<(), IdentityError> {
    let target = TargetDate::parse(exam_name, date)?;
    accounts::set_target_date(
        &state.db,
        account_id,
        Some((&target.exam_name, target.date)),
    )
    .await?;
    Ok(())
}

/// # Errors
///
/// `Storage` quando o banco falha.
pub async fn clear_target_date(state: &AppState, account_id: Uuid) -> Result<(), IdentityError> {
    Ok(accounts::set_target_date(&state.db, account_id, None).await?)
}

/// # Errors
///
/// `InvalidInput` quando os minutos não são 5, 15, 30 ou 60.
pub async fn set_session_timeout(
    state: &AppState,
    account_id: Uuid,
    minutes: i32,
) -> Result<(), IdentityError> {
    let timeout = IdleTimeout::parse(minutes)?;
    Ok(accounts::set_session_idle_minutes(&state.db, account_id, timeout.minutes()).await?)
}
