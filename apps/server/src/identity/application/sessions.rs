//! Abrir, resolver, listar e encerrar sessões.

use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::http::state::AppState;
use crate::identity::domain::account::IdleTimeout;
use crate::identity::domain::errors::IdentityError;
use crate::identity::domain::session::is_idle_expired;
use crate::identity::infrastructure::session_repository::{self as repo, NewSession};
use crate::identity::infrastructure::session_token::{hash_token, new_session_token};

/// Só grava `last_seen_at` quando passou mais que isso, para não escrever a cada requisição.
const TOUCH_INTERVAL: Duration = Duration::seconds(30);

pub struct OpenedSession {
    pub token: String,
    pub session_id: Uuid,
    pub account_id: Uuid,
    pub totp_verified: bool,
}

pub struct ResolvedSession {
    pub session_id: Uuid,
    pub account_id: Uuid,
    pub totp_verified: bool,
    pub time_zone: String,
    pub target_date: Option<time::Date>,
}

pub struct SessionView {
    pub id: Uuid,
    pub user_agent: Option<String>,
    pub created_at: OffsetDateTime,
    pub last_seen_at: OffsetDateTime,
    pub current: bool,
}

/// # Errors
///
/// `Storage` quando o banco falha.
pub async fn open_session(
    state: &AppState,
    account_id: Uuid,
    totp_verified: bool,
    user_agent: Option<&str>,
) -> Result<OpenedSession, IdentityError> {
    let token = new_session_token();
    let session_id = state.ids.new_id();
    let token_hash = hash_token(&token);
    let session = NewSession {
        id: session_id,
        account_id,
        token_hash: &token_hash,
        user_agent,
        totp_verified,
        now: state.clock.now(),
    };
    repo::insert(&state.db, &session).await?;
    Ok(OpenedSession {
        token,
        session_id,
        account_id,
        totp_verified,
    })
}

/// Acha a sessão do cookie; recusa a revogada e a que ficou ociosa além do tempo da conta.
///
/// # Errors
///
/// `Unauthenticated` sem sessão válida.
pub async fn resolve_session(
    state: &AppState,
    token: &str,
) -> Result<ResolvedSession, IdentityError> {
    let found = repo::find_active_by_token_hash(&state.db, &hash_token(token))
        .await?
        .ok_or(IdentityError::Unauthenticated)?;
    let now = state.clock.now();
    let idle = IdleTimeout::from_stored(found.session_idle_minutes);
    if is_idle_expired(found.last_seen_at, now, idle) {
        repo::revoke(&state.db, found.id, now).await?;
        return Err(IdentityError::Unauthenticated);
    }
    if now - found.last_seen_at > TOUCH_INTERVAL {
        repo::touch(&state.db, found.id, now).await?;
    }
    Ok(ResolvedSession {
        session_id: found.id,
        account_id: found.account_id,
        totp_verified: found.totp_verified,
        time_zone: found.time_zone,
        target_date: found.target_date,
    })
}

/// # Errors
///
/// `Storage` quando o banco falha.
pub async fn list_sessions(
    state: &AppState,
    account_id: Uuid,
    current: Uuid,
) -> Result<Vec<SessionView>, IdentityError> {
    let now = state.clock.now();
    let rows = repo::list_open(&state.db, account_id).await?;
    Ok(rows
        .into_iter()
        .filter(|row| {
            let idle = IdleTimeout::from_stored(row.session_idle_minutes);
            !is_idle_expired(row.last_seen_at, now, idle)
        })
        .map(|row| SessionView {
            current: row.id == current,
            id: row.id,
            user_agent: row.user_agent,
            created_at: row.created_at,
            last_seen_at: row.last_seen_at,
        })
        .collect())
}

/// # Errors
///
/// `SessionNotFound` quando a sessão não existe ou é de outra conta.
pub async fn revoke_session(
    state: &AppState,
    account_id: Uuid,
    session_id: Uuid,
) -> Result<(), IdentityError> {
    let revoked =
        repo::revoke_of_account(&state.db, session_id, account_id, state.clock.now()).await?;
    if revoked {
        Ok(())
    } else {
        Err(IdentityError::SessionNotFound)
    }
}

/// # Errors
///
/// `Storage` quando o banco falha.
pub async fn mark_totp_verified(state: &AppState, session_id: Uuid) -> Result<(), IdentityError> {
    Ok(repo::mark_totp_verified(&state.db, session_id).await?)
}
