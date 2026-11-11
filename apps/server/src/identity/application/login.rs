//! Login com senha, TOTP e bloqueio progressivo (RF-03, RF-04, CB-02).

use crate::http::state::AppState;
use crate::identity::application::sessions::{OpenedSession, open_session};
use crate::identity::application::throttle::{
    ensure_not_locked, register_failure, reset, throttle_key,
};
use crate::identity::application::totp::verify_second_factor;
use crate::identity::domain::errors::IdentityError;
use crate::identity::infrastructure::account_repository::{self as accounts, AccountRow};
use crate::identity::infrastructure::password_hasher::{verify_against_dummy, verify_password};
use crate::identity::infrastructure::throttle_repository::ThrottleScope;

pub struct LoginInput<'a> {
    pub email: &'a str,
    pub password: &'a str,
    pub totp: Option<&'a str>,
    pub user_agent: Option<&'a str>,
}

/// Confere senha e segundo fator da conta. Sem conta, gasta o mesmo tempo contra um hash fictício.
///
/// # Errors
///
/// `Internal` ou `Storage` em falha de infraestrutura.
pub async fn credentials_are_valid(
    state: &AppState,
    account: Option<&AccountRow>,
    password: &str,
    code: Option<&str>,
) -> Result<bool, IdentityError> {
    let Some(account) = account else {
        verify_against_dummy(password);
        return Ok(false);
    };
    let password_ok = account
        .password_hash
        .as_deref()
        .is_some_and(|hash| verify_password(password, hash));
    if !password_ok {
        return Ok(false);
    }
    verify_second_factor(state, account, code.unwrap_or_default()).await
}

/// # Errors
///
/// `InvalidCredentials` igual para conta inexistente, senha errada e TOTP errado;
/// `RateLimited` enquanto o bloqueio vale.
pub async fn login(
    state: &AppState,
    input: &LoginInput<'_>,
) -> Result<OpenedSession, IdentityError> {
    let email = input.email.trim().to_lowercase();
    let key = throttle_key(&email);
    ensure_not_locked(state, ThrottleScope::Login, &key).await?;
    let account = accounts::find_active_by_email(&state.db, &email).await?;
    let valid = credentials_are_valid(state, account.as_ref(), input.password, input.totp).await?;
    let Some(account) = account.filter(|_| valid) else {
        return Err(register_failure(
            state,
            ThrottleScope::Login,
            &key,
            IdentityError::InvalidCredentials,
        )
        .await);
    };
    reset(state, ThrottleScope::Login, &key).await?;
    let totp_verified = account.totp_confirmed_at.is_some();
    open_session(state, account.id, totp_verified, input.user_agent).await
}
