//! 2FA por TOTP: início, confirmação e conferência do segundo fator (RF-02, RF-03).

use uuid::Uuid;

use crate::http::state::AppState;
use crate::identity::application::sessions::mark_totp_verified;
use crate::identity::application::throttle::{
    ensure_not_locked, register_failure, reset, throttle_key,
};
use crate::identity::domain::errors::IdentityError;
use crate::identity::infrastructure::account_repository::{self as accounts, AccountRow};
use crate::identity::infrastructure::recovery_code_repository as recovery_codes;
use crate::identity::infrastructure::secret_box::SecretBox;
use crate::identity::infrastructure::session_token::hash_token;
use crate::identity::infrastructure::throttle_repository::ThrottleScope;
use crate::identity::infrastructure::totp_codec::{self, TotpEnrollment};

const RECOVERY_CODE_COUNT: usize = 8;

fn email_of(account: &AccountRow) -> &str {
    account.email.as_deref().unwrap_or_default()
}

/// # Errors
///
/// `Unauthenticated` sem conta, `InvalidInput` se o 2FA já foi confirmado.
pub async fn start_totp(
    state: &AppState,
    account_id: Uuid,
) -> Result<TotpEnrollment, IdentityError> {
    let account = accounts::find_active_by_id(&state.db, account_id)
        .await?
        .ok_or(IdentityError::Unauthenticated)?;
    if account.totp_confirmed_at.is_some() {
        return Err(IdentityError::InvalidInput { field: "step" });
    }
    let enrollment = totp_codec::enroll(email_of(&account))?;
    let sealed =
        SecretBox::from_config(&state.config)?.seal(enrollment.secret_base32.as_bytes())?;
    accounts::set_pending_secret(&state.db, account_id, &sealed).await?;
    Ok(enrollment)
}

/// Confirma o segredo pendente e devolve, uma única vez, os códigos de recuperação.
///
/// # Errors
///
/// `TotpInvalid` com código errado, `RateLimited` no bloqueio, `InvalidInput` sem início prévio.
pub async fn confirm_totp(
    state: &AppState,
    account_id: Uuid,
    session_id: Uuid,
    code: &str,
) -> Result<Vec<String>, IdentityError> {
    let key = throttle_key(&account_id.to_string());
    ensure_not_locked(state, ThrottleScope::Totp, &key).await?;
    let account = accounts::find_active_by_id(&state.db, account_id)
        .await?
        .ok_or(IdentityError::Unauthenticated)?;
    let pending = account
        .totp_pending_secret_enc
        .as_deref()
        .ok_or(IdentityError::InvalidInput { field: "step" })?;
    let secret = secret_from(state, pending)?;
    let now = state.clock.now();
    let step = totp_codec::matching_step(&secret, email_of(&account), code, now.unix_timestamp())?;
    let Some(step) = step else {
        return Err(
            register_failure(state, ThrottleScope::Totp, &key, IdentityError::TotpInvalid).await,
        );
    };
    accounts::confirm_pending_secret(&state.db, account_id, step, now).await?;
    mark_totp_verified(state, session_id).await?;
    reset(state, ThrottleScope::Totp, &key).await?;
    issue_recovery_codes(state, account_id).await
}

async fn issue_recovery_codes(
    state: &AppState,
    account_id: Uuid,
) -> Result<Vec<String>, IdentityError> {
    let codes: Vec<String> = (0..RECOVERY_CODE_COUNT)
        .map(|_| totp_codec::new_recovery_code())
        .collect();
    let rows: Vec<(Uuid, Vec<u8>)> = codes
        .iter()
        .map(|c| (state.ids.new_id(), hash_token(c)))
        .collect();
    recovery_codes::replace(&state.db, account_id, &rows, state.clock.now()).await?;
    Ok(codes)
}

fn secret_from(state: &AppState, sealed: &[u8]) -> Result<Vec<u8>, IdentityError> {
    let base32 = SecretBox::from_config(&state.config)?.open(sealed)?;
    totp_rs::Secret::Encoded(String::from_utf8_lossy(&base32).into_owned())
        .to_bytes()
        .map_err(|e| IdentityError::Internal(format!("segredo TOTP: {e:?}")))
}

/// Confere o segundo fator: o TOTP (cada passo vale uma vez) ou um código de recuperação.
/// Conta sem 2FA confirmado não tem segundo fator a conferir.
///
/// # Errors
///
/// `Internal` ou `Storage` em falha de infraestrutura; `Ok(false)` quando o código não vale.
pub async fn verify_second_factor(
    state: &AppState,
    account: &AccountRow,
    code: &str,
) -> Result<bool, IdentityError> {
    let Some(sealed) = account.totp_secret_enc.as_deref() else {
        return Ok(true);
    };
    let secret = secret_from(state, sealed)?;
    let now = state.clock.now();
    let step = totp_codec::matching_step(&secret, email_of(account), code, now.unix_timestamp())?;
    if let Some(step) = step {
        if account.totp_last_step.is_some_and(|last| step <= last) {
            return Ok(false);
        }
        accounts::set_last_step(&state.db, account.id, step).await?;
        return Ok(true);
    }
    let hash = hash_token(&code.trim().to_uppercase());
    Ok(recovery_codes::use_code(&state.db, account.id, &hash, now).await?)
}
