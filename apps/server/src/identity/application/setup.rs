//! Primeiro acesso: cria a conta de administração da instância vazia (RF-01).

use crate::http::state::AppState;
use crate::identity::application::sessions::{OpenedSession, open_session};
use crate::identity::application::throttle::{ensure_not_locked, register_failure, throttle_key};
use crate::identity::domain::account::{DisplayName, Email, Password, TimeZoneName};
use crate::identity::domain::errors::IdentityError;
use crate::identity::infrastructure::account_repository::{self as accounts, NewAccount};
use crate::identity::infrastructure::password_hasher::hash_password;
use crate::identity::infrastructure::throttle_repository::ThrottleScope;

/// Um contador só para a instância inteira: o primeiro acesso não tem identidade ainda.
const SETUP_KEY: &str = "setup";

pub struct SetupInput<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub password: &'a str,
    pub time_zone: &'a str,
    pub user_agent: Option<&'a str>,
}

/// # Errors
///
/// `Storage` quando o banco falha.
pub async fn setup_needed(state: &AppState) -> Result<bool, IdentityError> {
    Ok(accounts::find_active(&state.db).await?.is_none())
}

/// # Errors
///
/// `RateLimited` no bloqueio, `SetupAlreadyDone` quando já há conta e `InvalidInput` num campo inválido.
pub async fn setup(
    state: &AppState,
    input: &SetupInput<'_>,
) -> Result<OpenedSession, IdentityError> {
    let key = throttle_key(SETUP_KEY);
    ensure_not_locked(state, ThrottleScope::Setup, &key).await?;
    let name = DisplayName::parse(input.name)?;
    let email = Email::parse(input.email)?;
    let password = Password::parse(input.password)?;
    let time_zone = TimeZoneName::parse(input.time_zone)?;

    if !setup_needed(state).await? {
        return Err(register_failure(
            state,
            ThrottleScope::Setup,
            &key,
            IdentityError::SetupAlreadyDone,
        )
        .await);
    }
    let id = state.ids.new_id();
    let password_hash = hash_password(password.as_str())?;
    let account = NewAccount {
        id,
        name: name.as_str(),
        email: email.as_str(),
        password_hash: &password_hash,
        time_zone: time_zone.as_str(),
        now: state.clock.now(),
    };
    match accounts::insert(&state.db, &account).await {
        Ok(()) => open_session(state, id, false, input.user_agent).await,
        Err(sqlx::Error::Database(db)) if db.is_unique_violation() => {
            Err(IdentityError::SetupAlreadyDone)
        }
        Err(other) => Err(other.into()),
    }
}
