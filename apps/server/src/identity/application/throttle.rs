//! Bloqueio progressivo aplicado aos serviços que conferem segredos (RF-04).

use time::Duration;

use crate::http::state::AppState;
use crate::identity::domain::errors::IdentityError;
use crate::identity::domain::lockout::lockout_after;
use crate::identity::infrastructure::session_token::hash_token;
use crate::identity::infrastructure::throttle_repository::{self as repo, ThrottleScope};

/// Chave do contador: só o hash, para o banco não guardar e-mail em claro.
#[must_use]
pub fn throttle_key(raw: &str) -> Vec<u8> {
    hash_token(raw)
}

fn at_least_one_second(wait: Duration) -> Duration {
    Duration::seconds(wait.whole_seconds() + i64::from(wait.subsec_nanoseconds() > 0))
        .max(Duration::seconds(1))
}

/// # Errors
///
/// `RateLimited` enquanto o bloqueio vale.
pub async fn ensure_not_locked(
    state: &AppState,
    scope: ThrottleScope,
    key: &[u8],
) -> Result<(), IdentityError> {
    let now = state.clock.now();
    match repo::locked_until(&state.db, scope, key).await? {
        Some(until) if until > now => Err(IdentityError::RateLimited {
            retry_after: at_least_one_second(until - now),
        }),
        _ => Ok(()),
    }
}

/// Registra a falha e devolve o erro da resposta: `RateLimited` quando ela
/// aciona o bloqueio, ou `otherwise` enquanto ainda há tentativas livres.
pub async fn register_failure(
    state: &AppState,
    scope: ThrottleScope,
    key: &[u8],
    otherwise: IdentityError,
) -> IdentityError {
    let now = state.clock.now();
    let outcome = async {
        let failures =
            repo::register_failure(&state.db, state.ids.new_id(), scope, key, now).await?;
        let Some(wait) = lockout_after(failures) else {
            return Ok(otherwise);
        };
        repo::set_locked_until(&state.db, scope, key, now + wait).await?;
        Ok::<_, sqlx::Error>(IdentityError::RateLimited { retry_after: wait })
    }
    .await;
    outcome.unwrap_or_else(IdentityError::Storage)
}

/// # Errors
///
/// `Storage` quando o banco falha.
pub async fn reset(
    state: &AppState,
    scope: ThrottleScope,
    key: &[u8],
) -> Result<(), IdentityError> {
    Ok(repo::reset(&state.db, scope, key).await?)
}
