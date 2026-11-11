//! Exportação e exclusão dos dados pessoais (RF-07, RF-08).

use uuid::Uuid;

use crate::http::state::AppState;
use crate::identity::application::login::credentials_are_valid;
use crate::identity::application::throttle::{
    ensure_not_locked, register_failure, reset, throttle_key,
};
use crate::identity::domain::errors::IdentityError;
use crate::identity::infrastructure::account_repository::{self as accounts};
use crate::identity::infrastructure::personal_data_export::{self, PersonalDataExport};
use crate::identity::infrastructure::throttle_repository::ThrottleScope;

/// # Errors
///
/// `Unauthenticated` quando a conta não existe mais.
pub async fn export_personal_data(
    state: &AppState,
    account_id: Uuid,
) -> Result<PersonalDataExport, IdentityError> {
    let account = accounts::find_active_by_id(&state.db, account_id)
        .await?
        .ok_or(IdentityError::Unauthenticated)?;
    personal_data_export::collect(&state.db, &account, state.clock.now()).await
}

/// Confere senha e TOTP e anonimiza a conta; as linhas de estudo ficam ligadas ao id (RN-16).
///
/// # Errors
///
/// `InvalidCredentials` com senha ou código errados; `RateLimited` no bloqueio.
pub async fn delete_account(
    state: &AppState,
    account_id: Uuid,
    password: &str,
    totp: Option<&str>,
) -> Result<(), IdentityError> {
    let key = throttle_key(&format!("delete:{account_id}"));
    ensure_not_locked(state, ThrottleScope::Login, &key).await?;
    let account = accounts::find_active_by_id(&state.db, account_id)
        .await?
        .ok_or(IdentityError::Unauthenticated)?;
    if !credentials_are_valid(state, Some(&account), password, totp).await? {
        return Err(register_failure(
            state,
            ThrottleScope::Login,
            &key,
            IdentityError::InvalidCredentials,
        )
        .await);
    }
    reset(state, ThrottleScope::Login, &key).await?;
    Ok(accounts::anonymize(&state.db, account_id, state.clock.now()).await?)
}
